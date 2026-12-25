use super::argb_premultiplied;

#[test]
fn converts_rgba_to_premultiplied_native_argb() {
    let rgba = [255, 128, 64, 128, 10, 20, 30, 0, 1, 2, 3, 255];
    let mut output = [0; 12];
    argb_premultiplied(&rgba, &mut output);
    let pixels: Vec<u32> = output.chunks_exact(4).map(|p| u32::from_ne_bytes(p.try_into().unwrap())).collect();
    assert_eq!(pixels, [0x80804020, 0, 0xff010203]);
}
