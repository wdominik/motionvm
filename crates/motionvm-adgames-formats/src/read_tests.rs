use super::*;

#[test]
fn a_read_moves_the_cursor_and_a_short_one_leaves_it_where_it_was() {
    let data = [1u8, 2, 3, 4, 5, 6, 7];
    let mut c = Cursor::new(&data, 1);
    assert_eq!(c.u16().unwrap(), 0x0302);
    assert_eq!(c.u32().unwrap(), 0x0706_0504);
    assert!(matches!(
        c.u8(),
        Err(Error::Truncated {
            off: 7,
            need: 1,
            have: 7
        })
    ));
    assert_eq!(c.at(), 7);
    assert!(c.is_empty());
}

#[test]
fn records_and_fields_stay_inside_what_was_handed_over() {
    let data = [1u8, 0, 2, 0, 3, 0];
    let rows = records::<2>(&data, 2, 2).unwrap();
    assert_eq!(Record(&rows[1]).u16::<0>(), 3);
    assert!(records::<2>(&data, 2, 3).is_err());
    assert!(slice(&data, 5, 2).is_err());
    assert!(tail(&data, 6).unwrap().is_empty());
    assert!(tail(&data, 7).is_err());
}
