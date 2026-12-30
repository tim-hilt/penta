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
