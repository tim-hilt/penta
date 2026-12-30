use std::sync::Arc;

use super::runtime::*;

/// The length that the last function gave, as JavaScript reads it.
fn result_length() -> u32 {
    // SAFETY: the address is that of a static.
    unsafe { *penta_web_result_length() }
}

#[test]
fn a_block_of_a_result_has_its_length_beside_it_and_is_freed_once() {
    let block = give(vec![7, 8, 9]);
    assert_eq!(result_length(), 3);
    // SAFETY: the block was made above and is read before it is freed.
    assert_eq!(unsafe { std::slice::from_raw_parts(block, 3) }, [7, 8, 9]);
    assert_eq!(Reader::of_block(block, 3).remaining(), 3);
    penta_web_buffer_free(block, 3);
    let empty = give(Vec::new());
    assert_eq!(result_length(), 0);
    penta_web_buffer_free(empty, 0);
}

#[test]
fn a_block_that_the_client_writes_reads_back() {
    let block = penta_web_buffer_alloc(5);
    // SAFETY: the block has room for 5 bytes.
    unsafe { std::ptr::copy_nonoverlapping([1u8, 0, 0, 0, b'a'].as_ptr(), block, 5) };
    // JavaScript's `TextEncoder` only writes UTF-8: a lone surrogate arrives as U+FFFD,
    // so the strings in a block are not checked again.
    assert_eq!(Reader::of_block(block, 5).read::<&str>(), Ok("a"));
    penta_web_buffer_free(block, 5);
    penta_web_buffer_free(penta_web_buffer_alloc(0), 0);
}

#[test]
fn what_a_writer_gives_is_a_block_that_reads_back() {
    let mut writer = Writer::new();
    "é".to_owned().encode(&mut writer);
    let block = writer.give();
    let len = result_length();
    let mut reader = Reader::of_block(block, len);
    assert_eq!(reader.read::<&str>(), Ok("é"));
    assert_eq!(reader.remaining(), 0);
    penta_web_buffer_free(block, len);
}

struct Thing(u32);

#[test]
fn a_handle_gives_the_object_while_it_is_alive_and_each_one_is_a_reference() {
    let thing = Arc::new(Thing(7));
    let first = handle_of(&thing);
    let second = handle_of(&thing);
    assert_ne!(first, 0);
    assert_ne!(first, second);
    assert_eq!(Arc::strong_count(&thing), 3);
    assert!(Arc::ptr_eq(&share::<Thing>(first), &thing));
    assert_eq!(share::<Thing>(second).0, 7);
    release(first);
    assert_eq!(Arc::strong_count(&thing), 2);
    assert_eq!(share::<Thing>(second).0, 7);
    release(second);
    assert_eq!(Arc::strong_count(&thing), 1);
}

#[test]
#[should_panic(expected = "an object is used only while it is alive")]
fn a_handle_that_was_given_up_is_refused_also_when_its_slot_is_used_again() {
    let handle = handle_of(&Arc::new(Thing(1)));
    release(handle);
    let again = handle_of(&Arc::new(Thing(2)));
    assert_ne!(handle, again);
    let _keep_again = scopeguard(again);
    share::<Thing>(handle);
}

#[test]
#[should_panic(expected = "an object is given up only once")]
fn giving_a_handle_up_twice_is_refused() {
    let handle = handle_of(&Arc::new(Thing(1)));
    release(handle);
    release(handle);
}

#[test]
#[should_panic(expected = "a handle is used as the type it was made for")]
fn a_handle_of_another_type_is_refused() {
    let handle = handle_of(&Arc::new(Thing(1)));
    share::<String>(handle);
}

#[test]
#[should_panic(expected = "an object is used only while it is alive")]
fn handles_that_were_never_given_are_refused() {
    share::<Thing>(0);
}

#[test]
fn an_object_read_from_a_block_is_shared_and_one_written_is_a_new_handle() {
    let thing = Arc::new(Thing(5));
    let mut writer = Writer::new();
    thing.encode(&mut writer);
    let bytes = writer.into_bytes();
    let handle = u32::from_le_bytes(bytes[..4].try_into().unwrap());
    assert_eq!(Arc::strong_count(&thing), 2);
    let read: Arc<Thing> = Reader::new(&bytes).read().unwrap();
    assert!(Arc::ptr_eq(&read, &thing));
    drop(read);
    release(handle);
    assert_eq!(Arc::strong_count(&thing), 1);
}

/// Gives `handle` up when dropped, so that a test that panics leaves nothing behind.
fn scopeguard(handle: u32) -> impl Drop {
    struct Guard(u32);
    impl Drop for Guard {
        fn drop(&mut self) {
            release(self.0);
        }
    }
    Guard(handle)
}
