use super::runtime::*;
use std::sync::Arc;

fn written<T: Encode>(value: &T) -> Vec<u8> {
    let mut writer = Writer::new();
    value.encode(&mut writer);
    writer.finish().into_bytes()
}

fn round_trip<T: Encode + for<'a> Decode<'a> + PartialEq + std::fmt::Debug>(value: T) {
    let bytes = written(&value);
    let mut reader = Reader::new(&bytes);
    assert_eq!(reader.read::<T>(), Ok(value));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn the_layout_is_little_endian_and_packed() {
    assert_eq!(written(&0x0102_0304u32), [4, 3, 2, 1]);
    assert_eq!(written(&true), [1]);
    assert_eq!(written(&"é".to_owned()), [2, 0, 0, 0, 0xC3, 0xA9]);
    assert_eq!(written(&vec![7u8, 8]), [2, 0, 0, 0, 7, 8]);
    assert_eq!(written(&vec![1u16]), [1, 0, 0, 0, 1, 0]);
    assert_eq!(written(&None::<u8>), [0]);
    assert_eq!(written(&Some(9u8)), [1, 9]);
    assert_eq!(written(&1.0f32), [0, 0, 0x80, 0x3F]);
}

#[test]
fn values_round_trip() {
    round_trip(u64::MAX);
    round_trip(i64::MIN);
    round_trip(i8::MIN);
    round_trip(f64::INFINITY);
    round_trip(-0.0f32);
    round_trip(String::new());
    round_trip("日本語 🇩🇪 \0 inside".to_owned());
    round_trip(vec![Some("a".to_owned()), None]);
    round_trip(Some(Some(vec![1u32, 2, 3])));
    round_trip(vec![vec![0u8; 3], vec![]]);
}

#[test]
fn strings_and_bytes_are_read_where_they_are() {
    let bytes = written(&vec!["ab".to_owned(), "c".to_owned()]);
    let mut reader = Reader::new(&bytes);
    let strings: Vec<&str> = reader.read().unwrap();
    assert_eq!(strings, ["ab", "c"]);
    assert!(bytes.as_ptr_range().contains(&strings[0].as_ptr()));
    let bytes = written(&Some(vec![1u8, 2]));
    let found: Option<&[u8]> = Reader::new(&bytes).read().unwrap();
    assert_eq!(found, Some(&[1u8, 2][..]));
    assert_eq!(
        Reader::new(&[1, 0, 0, 0, 0xFF]).read::<&str>(),
        Err(Malformed::BadUtf8)
    );
}

#[test]
fn nan_keeps_its_bits() {
    let signalling = f64::from_bits(0x7FF0_0000_0000_0001);
    let bytes = written(&signalling);
    let back: f64 = Reader::new(&bytes).read().unwrap();
    assert_eq!(back.to_bits(), signalling.to_bits());
}

#[test]
fn reading_is_checked_against_the_end() {
    assert_eq!(Reader::new(&[]).read::<u8>(), Err(Malformed::Truncated));
    assert_eq!(
        Reader::new(&[1, 2, 3]).read::<u32>(),
        Err(Malformed::Truncated)
    );
    // A length that promises more than there is.
    let huge = u32::MAX.to_le_bytes();
    assert_eq!(
        Reader::new(&huge).read::<String>(),
        Err(Malformed::Truncated)
    );
    assert_eq!(
        Reader::new(&huge).read::<Vec<u64>>(),
        Err(Malformed::Truncated)
    );
    assert_eq!(
        Reader::new(&huge).read::<Vec<u8>>(),
        Err(Malformed::Truncated)
    );
}

#[test]
fn what_is_not_a_value_is_refused() {
    assert_eq!(Reader::new(&[2]).read::<bool>(), Err(Malformed::BadTag));
    assert_eq!(
        Reader::new(&[2]).read::<Option<u8>>(),
        Err(Malformed::BadTag)
    );
    assert_eq!(
        Reader::new(&[3, 0, 0, 0]).variant(3),
        Err(Malformed::BadTag)
    );
    assert_eq!(Reader::new(&[2, 0, 0, 0]).variant(3), Ok(2));
    let not_utf8 = [1, 0, 0, 0, 0xFF];
    assert_eq!(
        Reader::new(&not_utf8).read::<String>(),
        Err(Malformed::BadUtf8)
    );
}

#[test]
fn a_raw_reader_reads_what_a_pointer_holds_and_nothing_for_an_empty_one() {
    let bytes = [5u8, 6];
    assert_eq!(
        Reader::from_raw(bytes.as_ptr(), 2).read::<u16>(),
        Ok(0x0605)
    );
    assert_eq!(Reader::from_raw(std::ptr::null(), 0).remaining(), 0);
}

#[test]
fn a_buffer_gives_its_bytes_back() {
    let mut writer = Writer::new();
    "ab".to_owned().encode(&mut writer);
    let buffer = writer.finish();
    penta_buffer_free(buffer);
    assert_eq!(Writer::new().finish().into_bytes(), Vec::<u8>::new());
    assert_eq!(Buffer::of(vec![1, 2]).into_bytes(), [1, 2]);
}

#[test]
fn an_object_crosses_as_a_handle_that_counts_a_reference_until_released() {
    let object = std::sync::Arc::new(5u32);
    let bytes = written(&object);
    assert_eq!(bytes.len(), 8);
    assert_eq!(std::sync::Arc::strong_count(&object), 2);
    let handle = u64::from_le_bytes(bytes.try_into().unwrap());
    // Borrowing counts nothing, and sharing one.
    assert_eq!(*borrow::<u32>(handle), 5);
    assert_eq!(std::sync::Arc::strong_count(&object), 2);
    let shared = share::<u32>(handle);
    assert!(std::sync::Arc::ptr_eq(&shared, &object));
    assert_eq!(std::sync::Arc::strong_count(&object), 3);
    drop(shared);
    release::<u32>(handle);
    assert_eq!(std::sync::Arc::strong_count(&object), 1);
}

#[test]
fn an_object_that_is_read_is_a_reference_of_its_own() {
    let object = std::sync::Arc::new(String::from("kept"));
    let bytes = written(&object);
    let mut reader = Reader::new(&bytes);
    let read: std::sync::Arc<String> = reader.read().unwrap();
    assert!(std::sync::Arc::ptr_eq(&read, &object));
    assert_eq!(std::sync::Arc::strong_count(&object), 3);
    drop(read);
    // The reference of the handle is Swift's, given up by its release.
    release::<String>(u64::from_le_bytes(bytes.try_into().unwrap()));
    assert_eq!(std::sync::Arc::strong_count(&object), 1);
}

/// A method of a callback that gives back a copy of its arguments, as the client's would.
extern "C" fn echo_method(_: u64, args: *const u8, len: u64) -> Buffer {
    penta_buffer_copy(args, len)
}

#[test]
fn a_method_is_called_with_its_arguments_and_read_back() {
    let mut args = Writer::new();
    Encode::encode(&Some("é".to_owned()), &mut args);
    let back: Option<String> = call(echo_method, 7, args);
    assert_eq!(back.as_deref(), Some("é"));
}

#[test]
fn a_method_that_may_fail_gives_a_result() {
    let mut ok = Writer::new();
    Encode::encode(&0u8, &mut ok);
    Encode::encode(&5u32, &mut ok);
    assert_eq!(call::<Result<u32, String>>(echo_method, 0, ok), Ok(5));
    let mut err = Writer::new();
    Encode::encode(&1u8, &mut err);
    Encode::encode(&"no".to_owned(), &mut err);
    assert_eq!(
        call::<Result<u32, String>>(echo_method, 0, err),
        Err("no".to_owned())
    );
    assert_eq!(call::<()>(echo_method, 0, Writer::new()), ());
}

#[test]
#[should_panic(expected = "a callback's result is as the interface says")]
fn a_result_that_is_not_as_the_interface_says_is_a_bug() {
    let mut args = Writer::new();
    Encode::encode(&2u8, &mut args);
    let _ = call::<Result<u32, u8>>(echo_method, 0, args);
}

#[test]
#[should_panic(expected = "more than the interface says")]
fn a_result_with_bytes_left_is_a_bug() {
    let mut args = Writer::new();
    Encode::encode(&1u8, &mut args);
    Encode::encode(&2u8, &mut args);
    let _ = call::<u8>(echo_method, 0, args);
}

#[test]
fn what_swift_gives_to_rust_is_taken_over_and_what_it_keeps_is_shared() {
    let object = Arc::new(5u32);
    let handle = handle_of(&object);
    assert_eq!(Arc::strong_count(&object), 2);
    // Swift keeps its reference: reading shares.
    let bytes = written(&handle);
    let shared: Arc<u32> = Reader::new(&bytes).read().unwrap();
    assert_eq!(Arc::strong_count(&object), 3);
    drop(shared);
    // Swift retained one for Rust, as for a result: reading adopts it, and nothing is left over.
    retain::<u32>(handle);
    assert_eq!(Arc::strong_count(&object), 3);
    let adopted: Arc<u32> = Reader::adopting(&bytes).read().unwrap();
    assert_eq!(Arc::strong_count(&object), 3);
    drop(adopted);
    release::<u32>(handle);
    assert_eq!(Arc::strong_count(&object), 1);
}
