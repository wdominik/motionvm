//! Opaque label rows and read bounds from `0x12310` / `0x12364`.

use super::SlotLabels;

#[test]
fn labels_preserve_all_bytes_and_ignore_trailing_input() {
    let bytes: Vec<_> = (0..120).map(|n| u8::try_from(n).unwrap()).collect();
    let labels = SlotLabels::decode(&bytes).unwrap();
    assert_eq!(labels.as_bytes(), &bytes[..110]);
    assert_eq!(labels.row(9).unwrap(), &bytes[99..110]);
    assert!(labels.row(10).is_err());
    assert!(labels.row(usize::MAX).is_err());
    assert!(SlotLabels::decode(&bytes[..109]).is_err());
}
