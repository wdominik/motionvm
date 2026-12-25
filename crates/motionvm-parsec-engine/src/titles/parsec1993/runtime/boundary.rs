//! [`Api`] as the runtime answers it.
//!
//! The memory is answered from the copy of `DGROUP` and the frames; a
//! routine of the title's own runs as the logic has it; a routine of the
//! library that is not built says so and answers nothing.

use super::{
    Adventure, Api, Effect, Far, Sequence, dialogue, ending::Ending, files::FILE_NOT_FOUND,
    graphics, helpers, input, mouse, music, objects, panel, paths, picture, present, random,
    regions, riddle, rings, room, start, walkers, wipe, words,
};

impl Api for Adventure {
    fn byte(&self, addr: u16) -> u8 {
        self.mem_byte(addr)
    }
    fn set_byte(&mut self, addr: u16, v: u8) {
        self.set_mem_byte(addr, v);
    }
    fn word(&self, addr: u16) -> u16 {
        u16::from_le_bytes([self.mem_byte(addr), self.mem_byte(addr.wrapping_add(1))])
    }
    fn set_word(&mut self, addr: u16, v: u16) {
        let [lo, hi] = v.to_le_bytes();
        self.set_mem_byte(addr, lo);
        self.set_mem_byte(addr.wrapping_add(1), hi);
    }
    fn ds(&self, off: u16) -> Far {
        Far {
            off,
            seg: self.dgroup,
        }
    }
    fn frame_ptr(&self, below: u16) -> Far {
        self.frame_far(below)
    }
    fn far_byte(&mut self, at: Far) -> u8 {
        self.place(at).map_or(0, |b| *b)
    }
    fn set_far_byte(&mut self, at: Far, v: u8) {
        if let Some(b) = self.place(at) {
            *b = v;
        }
    }
    fn local(&self, i: usize) -> u16 {
        self.frame_local(i)
    }
    fn set_local(&mut self, i: usize, v: u16) {
        self.set_frame_local(i, v);
    }
    fn object_call(&mut self, routine: Far, code: u16) {
        self.handed_out(routine, code);
    }
    fn visit_setup(&mut self) {
        self.title(0x05C7, 0x0009, &[]);
    }
    fn visit_enter(&mut self, room: u16, entry: u16) {
        self.title(0x05C7, 0x0157, &[room, entry]);
    }
    fn visit_finish_entry(&mut self) {
        // The routine as far as its effect; the rest of it (`0x5CDD`)
        // once the effect has played.
        self.title(0x05C7, 0x003F, &[]);
        if self.effects_busy() {
            self.entry_tail = true;
        } else {
            self.title(0x05C7, 0x006D, &[]);
        }
    }
    fn dispatch(&mut self) {
        self.title(0x05C7, 0x16EF, &[]);
    }
    fn frame_pass(&mut self) {
        self.title(0x05C7, 0x0129, &[]);
    }
    fn visit_leave(&mut self) {
        // The routine as far as its effect; the rest of it (`0x5D89`)
        // once the effect has played.
        self.title(0x05C7, 0x00D5, &[]);
        if self.effects_busy() {
            self.exit_tail = true;
        } else {
            self.title(0x05C7, 0x0119, &[]);
        }
    }
    fn objs_save_state(&mut self, out: Far) -> u16 {
        room::save_state(self, out)
    }
    fn slot_unload(&mut self) {
        // The handler calls this after its leaving, which in the
        // original is over by then: while the leaving's effect plays,
        // it waits for the rest of the leaving.
        if self.exit_tail {
            self.unload = true;
        } else {
            self.slot_unloaded();
        }
    }
    fn default_response(&mut self) {
        self.title(0x05C7, 0x03FA, &[]);
    }
    fn pair_response(&mut self) {
        self.title(0x05C7, 0x036A, &[]);
    }
    fn fixed_response(&mut self) {
        self.title(0x05C7, 0x03E2, &[]);
    }
    fn input_poll(&mut self) {
        input::poll(self);
    }
    fn obj_find(&mut self, id: u16) -> Far {
        picture::find(self, id)
    }
    fn obj_invalidate(&mut self, rec: Far) {
        objects::invalidate(self, rec);
    }
    fn obj_frame(&mut self, rec: Far, frame: u16) {
        objects::frame(self, rec, frame);
    }
    fn hotspot_follow(&mut self, rec: Far) {
        room::follow(self, rec);
    }
    fn figure_face(&mut self, walker: Far, dir: u16) {
        walkers::turn_face(self, walker, dir);
    }
    fn inv_has(&mut self, item: u16) -> u16 {
        panel::has(self, item)
    }
    fn dialogue_start(&mut self, index: u16, speaker: Far) {
        self.framed(|me| dialogue::start(me, index, speaker));
    }
    fn effect_play(&mut self, sample: Far, id: u16, arg: u16) {
        music::effect(self, sample, id, arg);
    }
    fn graphics_load(&mut self, bank: u16, variant: u16) {
        self.framed(|me| graphics::load(me, bank, variant));
    }
    fn graphics_free(&mut self, bank: u16) {
        // `0771h:00CDh` (`0x77DD`–`0x781B`): a bank that is loaded goes
        // back to the heap, and its far pointer is cleared.
        let slot = 0x3419u16.wrapping_add(bank << 2);
        let block = Far {
            off: self.word(slot),
            seg: self.word(slot.wrapping_add(2)),
        };
        if block != Far::NULL {
            self.heap_release(block); // 0x7800
            self.set_word(slot.wrapping_add(2), 0);
            self.set_word(slot, 0);
        }
    }
    fn walker_snap(&mut self, walker: Far, node: u16, facing: u16) -> u16 {
        walkers::snap(self, walker, node, facing)
    }
    fn walker_walk_to(&mut self, walker: Far, node: u16, facing: u16) -> u16 {
        walkers::walk_to(self, walker, node, facing)
    }
    fn pointer_show(&mut self) {
        mouse::appear(self);
    }
    fn random(&mut self, lo: u16, hi: u16) -> u16 {
        random::random(self, lo, hi)
    }
    fn dos_time(&mut self, out: Far) {
        // `1974h:0021h` (`0x19761`–`0x19776`): `CX`, then `DX`.
        let [hour, minute, second, hundredth] = self.time_of_day();
        self.set_far_word(out, u16::from_le_bytes([minute, hour]));
        self.set_far_word(out.at(2), u16::from_le_bytes([hundredth, second]));
    }
    fn node_block(&mut self, walker: Far, node: u16) {
        walkers::block(self, walker, node);
    }
    fn node_open(&mut self, walker: Far, node: u16) {
        walkers::open(self, walker, node);
    }
    fn region_add(&mut self, region: Far) {
        regions::add(self, region);
    }
    fn region_remove(&mut self, region: Far) {
        regions::remove(self, region);
    }
    fn player_pose_begin(&mut self) {
        walkers::pose_begin(self);
    }
    fn player_pose_end(&mut self) {
        walkers::pose_end(self);
    }
    fn inv_give(&mut self, item: u16) {
        panel::give(self, item);
    }
    fn inv_take(&mut self, item: u16) {
        panel::take(self, item);
    }
    fn cancel_action(&mut self) {
        self.title(0x05C7, 0x1843, &[]);
    }
    fn randomize_digits(&mut self) {
        riddle::digits(self);
    }
    fn select_substitutions(&mut self, case_id: u16) {
        riddle::words(self, case_id);
    }
    fn dialogue_at(&mut self, index: u16, second: u16, third: u16) {
        self.framed(|me| dialogue::start_at(me, index, second, third));
    }
    fn pointer_shape_resync(&mut self) {
        mouse::resync(self);
    }
    fn room_redraw(&mut self) {
        picture::redraw(self);
    }
    fn dialogue_paint(&mut self) -> u16 {
        self.framed(|me| dialogue::paint(me))
    }
    fn panel_refresh(&mut self) {
        panel::refresh(self);
    }
    fn pointer_hide(&mut self) {
        mouse::hide(self);
    }
    fn pointer_unfreeze(&mut self) {
        mouse::unfreeze(self);
    }
    fn tiles_encode(&mut self) {
        self.tiles.encode();
    }
    fn tiles_copy(&mut self, src: Far, dst: Far) {
        self.tiles_copied(src, dst);
    }
    fn surface_select(&mut self, descriptor: Far) {
        self.target_select(descriptor);
    }
    fn setmem(&mut self, dst: Far, value: u16, n_bytes: u16) {
        helpers::setmem(self, dst, value, n_bytes);
    }
    fn pal_set(&mut self, rgb: Far, start: u16, count: u16) {
        self.colors_set(rgb, start, count);
    }
    fn rect_fill(&mut self, x: u16, y: u16, width: u16, height: u16, color: u16) -> u16 {
        self.target_fill((x, y), (width, height), color)
    }
    fn movmem(&mut self, src: Far, dst: Far, n_bytes: u16) {
        helpers::movmem(self, src, dst, n_bytes);
    }
    fn palette_scale(&mut self, src: Far, dst: Far, count: u16, factor_8_8: u16) {
        helpers::palette_scale(self, src, dst, count, factor_8_8);
    }
    fn play(&mut self, sequence: Box<dyn Sequence>) -> bool {
        self.sequence_begin(sequence)
    }
    fn wait_retrace(&mut self) {
        // `1383h:019Ah` waits for the screen's next retrace. Time is the
        // host's here: a step is a picture, and nothing waits inside one.
    }
    fn timer_check(&mut self) {
        // `11DBh:1949h` sets the chip going again where its count stands
        // still and no interrupt came since the last call. Here the
        // interrupts come by the host's clock, and none is lost.
    }
    fn sprite_draw(&mut self, x: u16, y: u16, sprite: Far) {
        self.sprite(x, y, sprite);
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
        self.target_to_screen((src_x, src_y), (width, height), (dst_x, dst_y));
    }
    fn tiles_mark(&mut self, x: u16, y: u16, width: u16, height: u16) {
        self.tiles.mark(x, y, width, height);
    }
    fn key_flush(&mut self) {
        input::flush(self);
    }
    fn effects_stop(&mut self) {
        music::effects_stop(self);
    }
    fn room_load(&mut self, number: u16) {
        self.framed(|me| room::load(me, number));
    }
    fn objs_restore_state(&mut self, row: Far) {
        room::restore(self, row);
    }
    fn entry_wipe(&mut self) {
        self.effect = Some(Effect::In(wipe::begin(self)));
    }
    fn entry_transition(&mut self) {
        // `0795h:039Fh` calls `0795h:0B53h` and nothing else.
        self.effect = Some(Effect::In(wipe::begin(self)));
    }
    fn song_start(&mut self, song: Far, count: u16) {
        music::start(self, song, count);
    }
    fn heap_available(&mut self) -> (u16, u16) {
        // `187Ah:0870h` asks DOS for its largest free block. What it
        // answers is the machine's and feeds only the statistics the
        // program keeps of its memory, which no play shows; the runtime
        // does not lay its data out in a machine's memory, so the answer
        // here is one fixed machine's and does not move with the run.
        let [a, b, c, d] = self.build.free_memory.to_le_bytes();
        (u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d]))
    }
    fn shift_right_signed(&mut self, low: u16, high: u16, count: u16) -> u16 {
        helpers::shift_right_signed(low, high, count).0
    }
    fn song_fade(&mut self, duration: u16) {
        // The routine as far as its wait; the rest of it (`0x138D`) once
        // the song is silent.
        self.fading = music::fade(self, duration);
    }
    fn exit_wipe(&mut self) {
        self.effect = Some(Effect::Out(wipe::begin_out(self)));
    }
    fn exit_transition(&mut self, effect: u16) {
        let rings = self.framed(|me| rings::begin(me, effect));
        self.effect = Some(Effect::Rings(rings));
    }
    fn song_stop(&mut self) {
        music::stop(self);
    }
    fn present_tiles(&mut self) {
        present::tiles(self);
    }
    fn tiles_clear(&mut self) {
        // `1458h:1FA4h` (`0x16524`–`0x16534`): every tile cleared.
        self.tiles.fill(0);
    }
    fn panel_register(&mut self) {
        panel::register(self);
    }
    fn walker_restore(&mut self, walker: Far) {
        walkers::restore(self, walker);
    }
    fn dialogue_setup(&mut self, enabled: u16) {
        self.framed(|me| dialogue::setup(me, enabled));
    }
    fn room26_go(&mut self, room: u16) {
        self.title(0x0A78, 0x00AC, &[room]);
    }
    fn room28_go(&mut self) {
        self.title(0x0AE1, 0x0212, &[]);
    }
    fn options(&mut self) -> bool {
        self.options_begin()
    }
    fn queue_line(&mut self, line: Far) {
        self.framed(|me| dialogue::queue(me, line));
    }
    fn record_find(&mut self, id: u16) -> Far {
        picture::find_record(self, id)
    }
    fn dialogue_input(&mut self) -> u16 {
        self.framed(|me| dialogue::input(me))
    }
    fn panel_input(&mut self) -> u16 {
        panel::input(self)
    }
    fn timer_period(&mut self, _period: u16) {
        // `11DBh:166Dh` has the chip interrupt on another period. The
        // handler counts by the cycles gone by, so the period changes
        // how often it runs and not what it counts in a given time; here
        // an interrupt is a tick's cycles throughout.
    }
    fn format_status(&mut self, out: Far, format: Far, first: Far, second: Option<Far>) {
        if !words::format(self, out, format, first, second) {
            self.unbuilt("a conversion other than a text", "1977h:003Ch");
        }
    }
    fn panel_status(&mut self, text: Far, mode: u16) {
        panel::status(self, text, mode);
    }
    fn dialogue_tick(&mut self, elapsed: u16) -> u16 {
        self.framed(|me| dialogue::tick(me, elapsed))
    }
    fn advance_objects(&mut self, elapsed: u16) {
        objects::advance_all(self, elapsed);
    }
    fn advance_walkers(&mut self, elapsed: u16) {
        walkers::advance(self, elapsed);
    }
    fn panel_suspend(&mut self) {
        panel::suspend(self);
    }
    fn terminate(&mut self, message: Far, argument: Option<Far>) -> u16 {
        self.stop(message, argument);
        0
    }
    fn song_lookup(&mut self, index: u16) -> Far {
        music::lookup(self, index)
    }
    fn tiles_set(&mut self) {
        // `1458h:1FC4h` (`0x16544`–`0x16555`): every tile marked.
        self.tiles.fill(1);
    }
    fn tiles_test(&mut self, x: u16, y: u16, width: u16, height: u16) -> u16 {
        self.tiles.test(x, y, width, height)
    }
    fn heap_release(&mut self, block: Far) {
        // What follows a fade that is waited for: the call comes when the
        // song is silent.
        if self.fading {
            self.released.push(block);
        } else {
            self.heap.release(block);
        }
    }
    fn make_path(&mut self, name: Far, buffer: Far, limit: u16) {
        paths::make_path(self, name, buffer, limit);
    }
    fn load_file(&mut self, descriptor: Far) {
        self.load(descriptor);
    }
    fn string_length(&mut self, text: Far) -> u16 {
        helpers::string_length(self, text)
    }
    fn random_seed(&mut self, low: u16, high: u16) {
        random::seed(self, low, high);
    }
    fn restore_slot(&mut self) {
        // `0A89h:044Ch`, which the table of rooms has as slot 31: the
        // reader of the saved game calls it near (`0xAA46`–`0xAA47`), and
        // does not come to it where the program ends over a block that
        // does not hold (`0xAA3D`).
        if self.stopped.is_none() {
            self.slot_entry(31);
        }
    }
    fn file_create(&mut self, path: Far, _attributes: u16) -> u16 {
        // The attribute is the archive's, which a file here has none of.
        self.create(path)
    }
    fn file_write(&mut self, handle: u16, source: Far, count: u16) -> u16 {
        self.write(handle, source, count)
    }
    fn file_close(&mut self, handle: u16) {
        self.written.remove(&handle);
    }
    fn engine_start(&mut self) {
        self.start();
    }
    fn load_panel_data(&mut self) {
        self.panel_load();
    }
    fn sound_entry(&mut self, _data: Far) {
        // `1188h:0210h` is a slot of the driver of notes, which is handed
        // the table of its notes. There is none here ([`super::sound`]).
    }
    fn string_compare(&mut self, first: Far, second: Far) -> u16 {
        helpers::string_compare(self, first, second)
    }
    fn file_open(&mut self, _path: Far, _mode: u16) -> u16 {
        // The statistics of an earlier run, which the program asks for with
        // the argument "STAT" alone (`0x05D6`): a host gives none.
        self.unbuilt("file_open", "180Fh:0005h");
        FILE_NOT_FOUND
    }
    fn file_read(&mut self, _handle: u16, _destination: Far, _count: u16) {
        self.unbuilt("file_read", "180Fh:009Fh");
    }
    fn save_load(&mut self) {
        self.read_saved();
    }
    fn surface_clear(&mut self, color: u16) {
        self.target_clear(color);
    }
    fn end_display(&mut self, which: u16) {
        self.endings.push_back(Ending::Page(which));
    }
    fn end_finish(&mut self) {
        self.endings.push_back(Ending::Names);
    }
    fn palette_block(&mut self, block: Far) {
        self.colors_block(block);
    }
    fn heap_allocate(&mut self, size: u16) -> Far {
        self.allocate(size)
    }
    fn sprite_state(&mut self) -> Far {
        // `16BCh:0E1Eh` (`0x179DE`–`0x179E3`): the far pointer to `00D4h`
        // of its own segment.
        start::SPRITE_AT
    }
    fn relocate_table(&mut self, table: Far) -> u16 {
        paths::relocate_table(self, table)
    }
    fn song_setup(&mut self) {
        music::setup(self);
    }
    fn save_write(&mut self) {
        self.title(0x0A89, 0x01CA, &[]);
    }
    #[cfg(test)]
    fn room_call(&mut self, _routine: Far) {
        // The main loop is turned inside out here: the program enters a
        // room's handler itself (`Program::tick`) and never calls this.
        self.unbuilt("room_call", "room_call");
    }
}
