use super::runtime::*;

fn written<T: Encode>(value: &T) -> Vec<u8> {
    let mut writer = Writer::new();
    writer.write(value);
    writer.into_bytes()
}

#[test]
fn the_layout_is_little_endian_and_packed() {
    assert_eq!(written(&0x0102_0304u32), [4, 3, 2, 1]);
    assert_eq!(written(&true), [1]);
    assert_eq!(written(&1.0f32), [0, 0, 0x80, 0x3F]);
    assert_eq!(written(&-2i16), [0xFE, 0xFF]);
}

#[test]
fn numbers_round_trip() {
    let mut writer = Writer::new();
    writer.write(&u64::MAX);
    writer.write(&i64::MIN);
    writer.write(&f64::INFINITY);
    writer.write(&false);
    let bytes = writer.into_bytes();
    let mut reader = Reader::new(&bytes);
    assert_eq!(reader.read::<u64>(), Ok(u64::MAX));
    assert_eq!(reader.read::<i64>(), Ok(i64::MIN));
    assert_eq!(reader.read::<f64>(), Ok(f64::INFINITY));
    assert_eq!(reader.read::<bool>(), Ok(false));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn reading_is_checked_against_the_end() {
    assert_eq!(
        Reader::new(&[1, 2]).read::<u32>(),
        Err(Malformed::Truncated)
    );
    assert_eq!(Reader::new(&[2]).read::<bool>(), Err(Malformed::BadTag));
}

#[test]
fn a_block_starts_with_its_length_and_is_freed_once() {
    let block = give(&[7, 8, 9]);
    assert_eq!(Reader::of_block(block).remaining(), 3);
    // SAFETY: the block was made above and is read before it is freed.
    assert_eq!(
        unsafe { std::slice::from_raw_parts(block, 7) },
        [3, 0, 0, 0, 7, 8, 9]
    );
    penta_web_buffer_free(block);
    let empty = penta_web_buffer_alloc(0);
    assert_eq!(Reader::of_block(empty).remaining(), 0);
    penta_web_buffer_free(empty);
}
