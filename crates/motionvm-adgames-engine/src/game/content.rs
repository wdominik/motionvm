//! Room busy predicate (`0x17BC8`) over runtime-decoded lists.

use super::Game;

impl Game {
    pub(crate) fn room_busy(&self, handler_room: usize) -> bool {
        if self.actors.busy() {
            return true;
        }
        let list = &self.data.content.busy[handler_room];
        // 0x17BF7 tests only the first entry for the sentinel.
        if list.first() == Some(&-1) {
            return false;
        }
        list.iter().any(|&entry| {
            let object = if entry < 0x49 {
                entry.wrapping_add(self.actors.player_object_base)
            } else {
                entry
            };
            self.scene.objects[self.scene.location_index()][crate::num::index(object)].drawn == 1
        })
    }
}
