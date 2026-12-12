//! IRQ capacity, overflow and poll gates read at BF XP01 `0x188EF`–`0x189D2`
//! and `0x18353`–`0x18365`; the six XP00/XP01 builds share these operations.

use super::KeyRing;

#[test]
fn separate_interrupts_hold_thirty_one_words_and_drop_newest_when_full() {
    let mut ring = KeyRing::default();
    for key in 1..=40 {
        ring.interrupt([key]);
    }
    let got: Vec<_> = std::iter::from_fn(|| ring.poll(0)).collect();
    assert_eq!(got, (1..=31).collect::<Vec<_>>());
}

#[test]
fn one_irq_keeps_its_local_cursor_after_the_full_check() {
    let mut ring = KeyRing::default();
    for key in 1..=31 {
        ring.interrupt([key]);
    }
    ring.interrupt([32, 33]);
    assert_eq!(ring.poll(0), Some(33));
    assert!(ring.is_empty());
}

#[test]
fn dequeue_and_irq_wrap_independently_and_flush_resets_both() {
    let mut ring = KeyRing::default();
    for key in 1..=30 {
        ring.interrupt([key]);
    }
    for key in 1..=20 {
        assert_eq!(ring.poll(0), Some(key));
    }
    for key in 31..=50 {
        ring.interrupt([key]);
    }
    for key in 21..=50 {
        assert_eq!(ring.poll(0), Some(key));
    }
    ring.interrupt([51, 52]);
    ring.clear();
    ring.interrupt([53]);
    assert_eq!(ring.poll(0), Some(53));
    assert_eq!(ring.poll(0), None);
}

#[test]
fn the_mouse_gate_uses_only_the_low_byte_but_zero_uses_the_whole_word() {
    for mouse in [1, 4, 5, 6, 7, 12, 0x100, 0x105] {
        let mut ring = KeyRing::default();
        ring.interrupt([65]);
        assert_eq!(ring.poll(mouse), None);
        assert_eq!(ring.poll(0), Some(65));
    }
    for mouse in [0, 8, 9, 10, 11, 0x108, 0xFF0B] {
        let mut ring = KeyRing::default();
        ring.interrupt([65, 66]);
        assert_eq!(ring.poll(mouse), Some(65));
        assert_eq!(ring.poll(0), Some(66));
    }
}

#[test]
fn a_zero_key_uses_one_poll_without_draining_the_next_key() {
    let mut ring = KeyRing::default();
    ring.interrupt([0, 65]);
    assert_eq!(ring.poll(0), None);
    assert_eq!(ring.poll(0), Some(65));
}
