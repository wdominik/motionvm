//! Verifies the NDX filename hash and its loc02/loc10 collision.

use super::*;

#[test]
fn loc01_pal() {
    let h = name_hash(b"loc01.pal");
    assert_eq!(h, 51630);
    assert_eq!(toc_bucket(h), 230);
}

#[test]
fn collision_loc02_loc10() {
    assert_eq!(name_hash(b"loc02.pal"), name_hash(b"loc10.pal"));
}
