//! Verifies overlay type coverage against shipping `CRAZY.EXE` object references.

use super::{OBJ_BASE, TYPE_BASE, TYPE_STRIDE, load_objects, load_types};
use crate::le::LeImage;

#[test]
fn loaded_types_cover_every_original_object_reference_and_the_final_clerk_rows() {
    let Some(path) = motionvm_adgames_testutil::executable() else {
        return;
    };
    let exe = LeImage::parse(&std::fs::read(&path).expect("read shipping executable"))
        .expect("shipping executable");
    let types = load_types(&exe).unwrap();
    let objects = load_objects(&exe).unwrap();
    let referenced: Vec<usize> = objects
        .iter()
        .flatten()
        .filter_map(|object| usize::try_from(object.typ).ok())
        .collect();
    assert_eq!(referenced.iter().copied().max(), Some(892));
    for index in referenced {
        assert!(
            types.get(index).is_some(),
            "missing original sprite type {index}"
        );
    }
    assert_eq!(types.len(), 893);
    assert_eq!(
        TYPE_BASE + u32::try_from(types.len() * TYPE_STRIDE).unwrap(),
        OBJ_BASE
    );
    assert_eq!(objects[0][0x59].typ, 890);
    assert_eq!(objects[0][0x5A].typ, 891);
    assert_eq!(objects[0][0x5B].typ, 892);
    assert_eq!(types[890].slots[0], (2761, 221, 56));
    assert_eq!(types[890].slots[5], (2762, 221, 56));
    assert_eq!(types[890].slots[18], (2748, 221, 56));
    assert_eq!(types[890].slots[19], (0, 0, 0));
    assert_eq!(types[892].slots[29], (2748, 221, 56));
}
