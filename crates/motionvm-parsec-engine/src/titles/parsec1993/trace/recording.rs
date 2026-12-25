//! The stand-in engine as the logic calls it: [`Api`] for [`Recording`].

use super::{Api, Far, Recording, STACK, in_frame};
use crate::num;
use crate::titles::parsec1993::{Sequence, Turn};
use std::fmt::Write as _;

impl Api for Recording {
    fn byte(&self, addr: u16) -> u8 {
        self.ds[usize::from(addr)]
    }
    fn set_byte(&mut self, addr: u16, v: u8) {
        self.write(addr, v);
    }
    fn word(&self, addr: u16) -> u16 {
        u16::from_le_bytes([
            self.ds[usize::from(addr)],
            self.ds[usize::from(addr.wrapping_add(1))],
        ])
    }
    fn set_word(&mut self, addr: u16, v: u16) {
        let [lo, hi] = v.to_le_bytes();
        self.write(addr, lo);
        self.write(addr.wrapping_add(1), hi);
    }
    fn ds(&self, off: u16) -> Far {
        Far {
            off,
            seg: self.dgroup,
        }
    }
    fn frame_ptr(&self, below: u16) -> Far {
        Far {
            off: 0u16.wrapping_sub(below),
            seg: STACK,
        }
    }
    fn far_byte(&mut self, at: Far) -> u8 {
        let a = match self.place(at) {
            Ok(offset) => return self.ds[usize::from(offset)],
            Err(a) => a,
        };
        match self.far.get(&a) {
            Some(&(_, v)) => v,
            None if in_frame(a) => self.framefill.unwrap_or(0),
            None => self.image.get(a).copied().unwrap_or(0),
        }
    }
    fn set_far_byte(&mut self, at: Far, v: u8) {
        let a = match self.place(at) {
            Ok(offset) => return self.write(offset, v),
            Err(a) => a,
        };
        let old = self.image.get(a).copied().unwrap_or(0);
        self.far.entry(a).or_insert((old, old)).1 = v;
    }
    fn local(&self, i: usize) -> u16 {
        self.locals.get(i).copied().unwrap_or(0)
    }
    fn set_local(&mut self, i: usize, v: u16) {
        if let Some(l) = self.locals.get_mut(i) {
            *l = v;
        }
    }

    fn visit_setup(&mut self) {
        self.call(self.routines.visit_setup, &[]);
    }
    fn visit_enter(&mut self, room: u16, entry: u16) {
        self.call(self.routines.visit_enter, &[room, entry]);
    }
    fn visit_finish_entry(&mut self) {
        self.call(self.routines.visit_finish_entry, &[]);
    }
    fn dispatch(&mut self) {
        self.call(self.routines.dispatch, &[]);
    }
    fn frame_pass(&mut self) {
        self.call(self.routines.frame_pass, &[]);
    }
    fn visit_leave(&mut self) {
        self.call(self.routines.visit_leave, &[]);
    }
    fn objs_save_state(&mut self, out: Far) -> u16 {
        self.call(self.routines.objs_save_state, &[out.off, out.seg])
    }
    fn slot_unload(&mut self) {
        self.call(self.routines.slot_unload, &[]);
    }
    fn default_response(&mut self) {
        self.call(self.routines.default_response, &[]);
    }
    fn pair_response(&mut self) {
        self.call(self.routines.pair_response, &[]);
    }
    fn fixed_response(&mut self) {
        self.call(self.routines.fixed_response, &[]);
    }
    fn input_poll(&mut self) {
        self.call(self.routines.input_poll, &[]);
        // The stand-in's frame clock: the engine writes between two
        // pictures, and asks for an exit after `frames`.
        self.frame += 1;
        let due: Vec<(u16, u16)> = self
            .pokes
            .iter()
            .filter(|p| p.0 == self.frame)
            .map(|p| (p.1, p.2))
            .collect();
        for (a, v) in due {
            self.poke(a, v);
        }
        if self.frame >= self.frames {
            self.poke(self.routines.exit_word, 0x00FF);
        }
    }
    fn obj_find(&mut self, id: u16) -> Far {
        self.record_lookup(self.routines.obj_find, id)
    }
    fn obj_invalidate(&mut self, rec: Far) {
        self.call(self.routines.obj_invalidate, &[rec.off, rec.seg]);
    }
    fn obj_frame(&mut self, rec: Far, frame: u16) {
        self.call(self.routines.obj_frame, &[rec.off, rec.seg, frame]);
    }
    fn hotspot_follow(&mut self, rec: Far) {
        self.call(self.routines.hotspot_follow, &[rec.off, rec.seg]);
    }
    fn figure_face(&mut self, walker: Far, dir: u16) {
        self.call(self.routines.figure_face, &[walker.off, walker.seg, dir]);
    }
    fn inv_has(&mut self, item: u16) -> u16 {
        self.call(self.routines.inv_has, &[item])
    }
    fn dialogue_start(&mut self, index: u16, speaker: Far) {
        self.call(
            self.routines.dialogue_start,
            &[index, speaker.off, speaker.seg],
        );
    }
    fn effect_play(&mut self, sample: Far, id: u16, arg: u16) {
        self.call(
            self.routines.effect_play,
            &[sample.off, sample.seg, id, arg],
        );
    }
    fn graphics_load(&mut self, bank: u16, variant: u16) {
        self.call(self.routines.graphics_load, &[bank, variant]);
    }
    fn graphics_free(&mut self, bank: u16) {
        self.call(self.routines.graphics_free, &[bank]);
    }
    fn walker_snap(&mut self, walker: Far, node: u16, facing: u16) -> u16 {
        self.call(
            self.routines.walker_snap,
            &[walker.off, walker.seg, node, facing],
        )
    }
    fn walker_walk_to(&mut self, walker: Far, node: u16, facing: u16) -> u16 {
        self.call(
            self.routines.walker_walk_to,
            &[walker.off, walker.seg, node, facing],
        )
    }
    fn pointer_show(&mut self) {
        self.call(self.routines.pointer_show, &[]);
    }
    fn random(&mut self, lo: u16, hi: u16) -> u16 {
        self.call(self.routines.random, &[lo, hi]);
        if lo >= hi {
            return lo;
        }
        // 0x1845B–0x1848C, the three partial products retain 32 bits.
        let seed = self.routines.random_state;
        let old = u32::from_le_bytes([0, 1, 2, 3].map(|i| self.far_byte(seed.at(i))));
        let next = old.wrapping_mul(0x0019_660D).wrapping_add(0x3619_1149);
        let [a, b, c, d] = next.to_le_bytes();
        let high = u16::from_le_bytes([c, d]);
        self.set_far_word(seed.at(2), high);
        self.set_far_word(seed, u16::from_le_bytes([a, b]));
        // 0x18497–0x1849C use the high word as dividend and a 16-bit divisor.
        let width = (hi - lo).wrapping_add(1);
        assert_ne!(width, 0, "0x1849C divides by the wrapped range width");
        lo + high % width
    }
    fn dos_time(&mut self, out: Far) {
        self.call(self.routines.dos_time, &[out.off, out.seg]);
        self.set_far_word(out, self.clock[0]); // 0x1976B
        self.set_far_word(out.at(2), self.clock[1]); // 0x19771
    }
    fn node_block(&mut self, walker: Far, node: u16) {
        self.call(self.routines.node_block, &[walker.off, walker.seg, node]);
    }
    fn node_open(&mut self, walker: Far, node: u16) {
        self.call(self.routines.node_open, &[walker.off, walker.seg, node]);
    }
    fn region_add(&mut self, region: Far) {
        self.call(self.routines.region_add, &[region.off, region.seg]);
    }
    fn region_remove(&mut self, region: Far) {
        self.call(self.routines.region_remove, &[region.off, region.seg]);
    }
    fn player_pose_begin(&mut self) {
        self.call(self.routines.player_pose_begin, &[]);
    }
    fn player_pose_end(&mut self) {
        self.call(self.routines.player_pose_end, &[]);
    }
    fn inv_give(&mut self, item: u16) {
        self.call(self.routines.inv_give, &[item]);
    }
    fn inv_take(&mut self, item: u16) {
        self.call(self.routines.inv_take, &[item]);
    }
    fn cancel_action(&mut self) {
        self.call(self.routines.cancel_action, &[]);
    }
    fn randomize_digits(&mut self) {
        self.call(self.routines.randomize_digits, &[]);
    }
    fn select_substitutions(&mut self, case_id: u16) {
        self.call(self.routines.select_substitutions, &[case_id]);
    }
    fn dialogue_at(&mut self, index: u16, second: u16, third: u16) {
        self.call(self.routines.dialogue_at, &[index, second, third]);
    }
    fn pointer_shape_resync(&mut self) {
        self.call(self.routines.pointer_shape_resync, &[]);
    }
    fn room_redraw(&mut self) {
        self.call(self.routines.room_redraw, &[]);
    }
    fn dialogue_paint(&mut self) -> u16 {
        self.call(self.routines.dialogue_paint, &[])
    }
    fn panel_refresh(&mut self) {
        self.call(self.routines.panel_refresh, &[]);
    }
    fn pointer_hide(&mut self) {
        self.call(self.routines.pointer_hide, &[]);
    }
    fn pointer_unfreeze(&mut self) {
        self.call(self.routines.pointer_unfreeze, &[]);
    }
    fn tiles_encode(&mut self) {
        self.call(self.routines.tiles_encode, &[]);
    }
    fn tiles_copy(&mut self, src: Far, dst: Far) {
        self.call(
            self.routines.tiles_copy,
            &[src.off, src.seg, dst.off, dst.seg],
        );
    }
    fn surface_select(&mut self, descriptor: Far) {
        self.call(
            self.routines.surface_select,
            &[descriptor.off, descriptor.seg],
        );
    }
    fn setmem(&mut self, dst: Far, value: u16, n_bytes: u16) {
        self.call(self.routines.setmem, &[dst.off, dst.seg, value, n_bytes]);
        // 0x18730–0x1873B replicate AL through all destination bytes.
        for i in 0..n_bytes {
            self.set_far_byte(dst.at(i), num::low8(value));
        }
    }
    fn pal_set(&mut self, rgb: Far, start: u16, count: u16) {
        // The colors are the call: three bytes for each of `count` entries.
        let mut colors = String::from(";");
        for i in 0..count.wrapping_mul(3) {
            write!(colors, "{:02x}", self.far_byte(rgb.at(i))).unwrap();
        }
        self.call_with(
            self.routines.pal_set,
            &[rgb.off, rgb.seg, start, count],
            &colors,
        );
    }
    fn rect_fill(&mut self, x: u16, y: u16, width: u16, height: u16, color: u16) -> u16 {
        self.call(self.routines.rect_fill, &[x, y, width, height, color])
    }
    fn movmem(&mut self, src: Far, dst: Far, n_bytes: u16) {
        let mut content = String::new();
        if self.framefill.is_some() {
            for p in [src, dst] {
                if p.seg == STACK {
                    write!(content, ";{:04x}", p.off.wrapping_neg()).expect("writing to a string");
                }
            }
        }
        self.call_with(
            self.routines.movmem,
            &[src.off, src.seg, dst.off, dst.seg, n_bytes],
            &content,
        );
        // Each word is read before either byte is written (0x18757).
        for i in 0..n_bytes / 2 {
            let word = self.far_word(src.at(i * 2));
            self.set_far_word(dst.at(i * 2), word);
        }
        if n_bytes & 1 != 0 {
            let last = self.far_byte(src.at(n_bytes - 1));
            self.set_far_byte(dst.at(n_bytes - 1), last);
        }
    }
    fn palette_scale(&mut self, src: Far, dst: Far, count: u16, factor_8_8: u16) {
        self.call(
            self.routines.palette_scale,
            &[src.off, src.seg, dst.off, dst.seg, count, factor_8_8],
        );
        // 0x889 wraps CX. The nonzero factor loop decrements after
        // the first store, whereas the zero fill uses REP (0x8B5–0x8BC).
        let mut n = count.wrapping_mul(3);
        if n == 0 && factor_8_8 == 0 {
            return;
        }
        let mut i = 0u16;
        loop {
            let value = if factor_8_8 == 0 {
                0
            } else {
                // 0x89E–0x8B4, round on bit 7 and clamp to six bits.
                let product = u32::from(self.far_byte(src.at(i))) * u32::from(factor_8_8);
                ((product + 128) >> 8).min(63).to_le_bytes()[0]
            };
            self.set_far_byte(dst.at(i), value);
            n = n.wrapping_sub(1);
            if n == 0 {
                break;
            }
            i = i.wrapping_add(1);
        }
    }
    fn play(&mut self, mut sequence: Box<dyn Sequence>) -> bool {
        loop {
            match sequence.turn(self) {
                Turn::Retrace => self.wait_retrace(),
                Turn::Over(stays) => return stays,
            }
        }
    }
    fn wait_retrace(&mut self) {
        self.call(self.routines.wait_retrace, &[]);
    }
    fn timer_check(&mut self) {
        self.call(self.routines.timer_check, &[]);
    }
    fn sprite_draw(&mut self, x: u16, y: u16, sprite: Far) {
        self.call(self.routines.sprite_draw, &[x, y, sprite.off, sprite.seg]);
    }
    fn screen_copy(
        &mut self,
        src_x: u16,
        src_y: u16,
        width: u16,
        height: u16,
        dst_x: u16,
        dst_y: u16,
    ) {
        self.call(
            self.routines.screen_copy,
            &[src_x, src_y, width, height, dst_x, dst_y],
        );
    }
    fn tiles_mark(&mut self, x: u16, y: u16, width: u16, height: u16) {
        self.call(self.routines.tiles_mark, &[x, y, width, height]);
    }
    fn key_flush(&mut self) {
        self.call(self.routines.key_flush, &[]);
    }
    fn effects_stop(&mut self) {
        self.call(self.routines.effects_stop, &[]);
    }
    fn room_load(&mut self, room: u16) {
        self.call(self.routines.room_load, &[room]);
    }
    fn objs_restore_state(&mut self, row: Far) {
        self.call(self.routines.objs_restore_state, &[row.off, row.seg]);
    }
    fn entry_wipe(&mut self) {
        self.call(self.routines.entry_wipe, &[]);
    }
    fn entry_transition(&mut self) {
        self.call(self.routines.entry_transition, &[]);
    }
    fn song_start(&mut self, song: Far, count: u16) {
        self.call(self.routines.song_start, &[song.off, song.seg, count]);
    }
    fn heap_available(&mut self) -> (u16, u16) {
        let name = self.routines.heap_available;
        (
            self.call(name, &[]),
            self.high.get(name).copied().unwrap_or(0),
        )
    }
    fn shift_right_signed(&mut self, low: u16, high: u16, count: u16) -> u16 {
        self.call(self.routines.shift_right_signed, &[low, high, count]);
        let value = (i32::from(high.cast_signed()) << 16) | i32::from(low);
        let [lo, hi, _, _] = value.wrapping_shr(u32::from(count)).to_le_bytes();
        u16::from_le_bytes([lo, hi])
    }
    fn song_fade(&mut self, duration: u16) {
        self.call(self.routines.song_fade, &[duration]);
    }
    fn exit_wipe(&mut self) {
        self.call(self.routines.exit_wipe, &[]);
    }
    fn exit_transition(&mut self, effect: u16) {
        self.call(self.routines.exit_transition, &[effect]);
    }
    fn song_stop(&mut self) {
        self.call(self.routines.song_stop, &[]);
    }
    fn present_tiles(&mut self) {
        self.call(self.routines.present_tiles, &[]);
    }
    fn tiles_clear(&mut self) {
        self.call(self.routines.tiles_clear, &[]);
    }
    fn panel_register(&mut self) {
        self.call(self.routines.panel_register, &[]);
    }
    fn walker_restore(&mut self, walker: Far) {
        self.call(self.routines.walker_restore, &[walker.off, walker.seg]);
    }
    fn dialogue_setup(&mut self, enabled: u16) {
        self.call(self.routines.dialogue_setup, &[enabled]);
    }
    fn room26_go(&mut self, room: u16) {
        self.call(self.routines.room26_go, &[room]);
    }
    fn room28_go(&mut self) {
        self.call(self.routines.room28_go, &[]);
    }
    fn object_call(&mut self, routine: Far, code: u16) {
        self.call(self.routines.object_call, &[routine.off, routine.seg, code]);
    }
    fn options(&mut self) -> bool {
        self.call(self.routines.options, &[]);
        true
    }
    fn queue_line(&mut self, line: Far) {
        self.call(self.routines.queue_line, &[line.off, line.seg]);
    }
    fn record_find(&mut self, id: u16) -> Far {
        self.record_lookup(self.routines.record_find, id)
    }
    fn dialogue_input(&mut self) -> u16 {
        self.call(self.routines.dialogue_input, &[])
    }
    fn panel_input(&mut self) -> u16 {
        self.call(self.routines.panel_input, &[])
    }
    fn timer_period(&mut self, period: u16) {
        self.call(self.routines.timer_period, &[period]);
    }
    fn format_status(&mut self, out: Far, format: Far, first: Far, second: Option<Far>) {
        let mut words = vec![
            out.off, out.seg, format.off, format.seg, first.off, first.seg,
        ];
        if let Some(name) = second {
            words.extend([name.off, name.seg]);
        }
        self.call(self.routines.format_status, &words);
    }
    fn panel_status(&mut self, text: Far, mode: u16) {
        let first = self.far_byte(text);
        self.call_with(
            self.routines.panel_status,
            &[text.off, text.seg, mode],
            &format!(";{first:02x}/{:04x}", 0_u16.wrapping_sub(text.off)),
        );
    }
    fn dialogue_tick(&mut self, elapsed: u16) -> u16 {
        self.call(self.routines.dialogue_tick, &[elapsed])
    }
    fn advance_objects(&mut self, elapsed: u16) {
        self.call(self.routines.advance_objects, &[elapsed]);
    }
    fn advance_walkers(&mut self, elapsed: u16) {
        self.call(self.routines.advance_walkers, &[elapsed]);
    }
    fn panel_suspend(&mut self) {
        self.call(self.routines.panel_suspend, &[]);
    }
    fn room_call(&mut self, routine: Far) {
        self.call(self.routines.room_call, &[routine.off, routine.seg]);
    }
    fn save_write(&mut self) {
        self.call(self.routines.save_write, &[]);
    }
    fn song_setup(&mut self) {
        self.call(self.routines.song_setup, &[]);
    }
    fn relocate_table(&mut self, table: Far) -> u16 {
        self.call(self.routines.relocate_table, &[table.off, table.seg])
    }
    fn sprite_state(&mut self) -> Far {
        let name = self.routines.sprite_state;
        Far {
            off: self.call(name, &[]),
            seg: self.high.get(name).copied().unwrap_or(0),
        }
    }
    fn heap_allocate(&mut self, size: u16) -> Far {
        let name = self.routines.heap_allocate;
        Far {
            off: self.call(name, &[size]),
            seg: self.high.get(name).copied().unwrap_or(0),
        }
    }
    fn palette_block(&mut self, block: Far) {
        self.call(self.routines.palette_block, &[block.off, block.seg]);
    }
    fn end_finish(&mut self) {
        self.call(self.routines.end_finish, &[]);
    }
    fn end_display(&mut self, which: u16) {
        self.call(self.routines.end_display, &[which]);
    }
    fn surface_clear(&mut self, color: u16) {
        self.call(self.routines.surface_clear, &[color]);
    }
    fn save_load(&mut self) {
        self.call(self.routines.save_load, &[]);
    }
    fn file_read(&mut self, handle: u16, destination: Far, count: u16) {
        self.call(
            self.routines.file_read,
            &[handle, destination.off, destination.seg, count],
        );
    }
    fn file_open(&mut self, path: Far, mode: u16) -> u16 {
        self.call(self.routines.file_open, &[path.off, path.seg, mode])
    }
    fn string_compare(&mut self, first: Far, second: Far) -> u16 {
        self.call(
            self.routines.string_compare,
            &[first.off, first.seg, second.off, second.seg],
        )
    }
    fn sound_entry(&mut self, data: Far) {
        self.call(self.routines.sound_entry, &[data.off, data.seg]);
    }
    fn load_panel_data(&mut self) {
        self.call(self.routines.load_panel_data, &[]);
    }
    fn engine_start(&mut self) {
        self.call(self.routines.engine_start, &[]);
    }
    fn file_close(&mut self, handle: u16) {
        self.call(self.routines.file_close, &[handle]);
    }
    fn file_write(&mut self, handle: u16, source: Far, count: u16) -> u16 {
        self.call(
            self.routines.file_write,
            &[handle, source.off, source.seg, count],
        )
    }
    fn file_create(&mut self, path: Far, attributes: u16) -> u16 {
        self.call(self.routines.file_create, &[path.off, path.seg, attributes])
    }
    fn restore_slot(&mut self) {
        self.call(self.routines.restore_slot, &[]);
    }
    fn random_seed(&mut self, low: u16, high: u16) {
        self.call(self.routines.random_seed, &[low, high]);
        let seed = self.routines.random_state;
        self.set_far_word(seed, low);
        self.set_far_word(seed.at(2), high);
    }
    fn string_length(&mut self, text: Far) -> u16 {
        self.call(self.routines.string_length, &[text.off, text.seg])
    }
    fn load_file(&mut self, descriptor: Far) {
        let mut content = format!(";{:04x}", descriptor.off.wrapping_neg());
        for k in [0x55, 0x57, 0x59, 0x5B] {
            write!(content, "/{:04x}", self.far_word(descriptor.at(k)))
                .expect("writing to a string");
        }
        self.call_with(
            self.routines.load_file,
            &[descriptor.off, descriptor.seg],
            &content,
        );
        if let Some(row) = self.loaded.pop_front() {
            for (k, v) in [0x51, 0x53, 0x59, 0x5B].into_iter().zip(row) {
                self.set_far_word(descriptor.at(k), v);
            }
        }
    }
    fn make_path(&mut self, name: Far, buffer: Far, limit: u16) {
        let mut content = format!(";{:04x}", buffer.off.wrapping_neg());
        if self.framefill.is_some() {
            for k in [0x55, 0x57, 0x59, 0x5B] {
                write!(content, "/{:04x}", self.far_word(buffer.at(k)))
                    .expect("writing to a string");
            }
        }
        self.call_with(
            self.routines.make_path,
            &[name.off, name.seg, buffer.off, buffer.seg, limit],
            &content,
        );
    }
    fn heap_release(&mut self, block: Far) {
        self.call(self.routines.heap_release, &[block.off, block.seg]);
    }
    fn tiles_test(&mut self, x: u16, y: u16, width: u16, height: u16) -> u16 {
        self.call(self.routines.tiles_test, &[x, y, width, height])
    }
    fn tiles_set(&mut self) {
        self.call(self.routines.tiles_set, &[]);
    }
    fn song_lookup(&mut self, index: u16) -> Far {
        let name = self.routines.song_lookup;
        Far {
            off: self.call(name, &[index]),
            seg: self.high.get(name).copied().unwrap_or(0),
        }
    }
    fn terminate(&mut self, message: Far, argument: Option<Far>) -> u16 {
        let mut args = vec![message.off, message.seg];
        if let Some(p) = argument {
            args.extend([p.off, p.seg]);
        }
        self.call(self.routines.terminate, &args)
    }
}
