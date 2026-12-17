//! Map navigation commands: Join, MoveToCell, Walk, SetSpawn, Yulgar
//! (aligned with Grimlite-Li `CmdJoin`, `CmdMoveToCell`, `CmdWalk`, `CmdSetSpawn`, `CmdYulgar`).

use super::CommandContext;
use crate::gbot::BotCommand;
use crate::host::FlashArg;

pub fn execute(ctx: &mut CommandContext<'_>, cmd: &BotCommand) -> usize {
    match cmd {
        BotCommand::Join { map, cell, pad } => {
            ensure_in_map_and_cell(ctx, map, cell, pad);
        }
        BotCommand::Join2 {
            map,
            room,
            cell,
            pad,
        } => {
            let resolved_map = ctx.resolve(map);
            let resolved_room = ctx.resolve(room);
            let target = compose_join2_map(&resolved_map, &resolved_room);
            if !room.trim().is_empty() && target == resolved_map.trim() {
                ctx.bot.logs.push_debug(format!(
                    "[Join2] Room `{room}` unresolved/empty; joining `{target}` without private room"
                ));
            }
            ensure_in_map_and_cell(ctx, &target, cell, pad);
        }
        BotCommand::MoveToCell { cell, pad } => {
            let c = ctx.resolve(cell);
            let p = ctx.resolve(pad);
            move_to_cell_loop(ctx, &c, &p);
        }
        BotCommand::Walk { x, y } => {
            let _ = ctx
                .flash
                .call_bool("walkTo", &[FlashArg::from(*x), FlashArg::from(*y)]);
            ctx.wait_until(5000, 150, || {
                match ctx.flash.call_json::<[i32; 2]>("getPosition", &[]) {
                    Ok(pos) => (pos[0] - *x).abs() <= 10 && (pos[1] - *y).abs() <= 10,
                    Err(_) => true,
                }
            });
        }
        BotCommand::SetSpawn => {
            let _ = ctx.flash.call_bool("setSpawnPoint", &[]);
        }
        _ => {}
    }
    ctx.idx + 1
}

/// Shared SSOT helper matching Grimlite-Li `CmdMoveToCell.cs`:
/// skips immediately if already in target cell, otherwise retries until cell matches.
pub fn move_to_cell_loop(ctx: &CommandContext<'_>, cell: &str, pad: &str) {
    if cell.is_empty() {
        return;
    }
    // Moving cells is rejected while in combat / map still loading; leave
    // combat first and retry longer than the old 6x500ms, which left
    // accounts stuck on the spawn cell (e.g. icestormarena/Enter instead
    // of r3c) with no visible error.
    if ctx.is_in_combat() {
        ctx.exit_combat_in_place(500);
    }
    for _ in 0..16 {
        if !ctx.is_running() {
            break;
        }
        if ctx.bot.player_snapshot().cell.eq_ignore_ascii_case(cell) {
            return;
        }
        let _ = ctx
            .flash
            .call_bool("moveToCell", &[FlashArg::from(cell), FlashArg::from(pad)]);
        ctx.sleep(600);
    }
    let snap = ctx.bot.player_snapshot();
    if !snap.cell.eq_ignore_ascii_case(cell) {
        let msg = format!(
            "gagal pindah cell ke {cell}/{pad}, masih di {}/{}",
            snap.map, snap.cell
        );
        ctx.bot.logs.push_debug(format!("[Map] {msg}"));
        crate::party::set_member_note(&ctx.username, &msg);
    }
}

/// Shared SSOT helper matching Grimlite-Li `CmdJoin.cs`:
/// - Skips re-joining if already in target map (only moves cell if needed + sets spawn).
/// - Exits combat to `Blank, Spawn` before transferring maps.
/// - Waits for `Player.Map == base_map` (5s) and `!isMapLoading()` (40s), then moves cell & sets spawn.
pub fn ensure_in_map_and_cell(ctx: &CommandContext<'_>, map: &str, cell: &str, pad: &str) {
    let m = normalize_join_map(&ctx.resolve(map));
    let c = ctx.resolve(cell);
    let p = ctx.resolve(pad);
    let base_map = m.split('-').next().unwrap_or(&m);

    let snap = ctx.bot.player_snapshot();
    if snap.map.eq_ignore_ascii_case(base_map) {
        if !c.is_empty() && !snap.cell.eq_ignore_ascii_case(&c) {
            move_to_cell_loop(ctx, &c, &p);
        }
        let _ = ctx.flash.call_bool("setSpawnPoint", &[]);
        return;
    }

    ctx.exit_combat_to_blank(1500);
    join_map_wait(ctx, &m, &c, &p, 3);

    if !c.is_empty() && !ctx.bot.player_snapshot().cell.eq_ignore_ascii_case(&c) {
        move_to_cell_loop(ctx, &c, &p);
    }
    let _ = ctx.flash.call_bool("setSpawnPoint", &[]);
}

fn join_map_wait(ctx: &CommandContext<'_>, map: &str, cell: &str, pad: &str, tries: usize) {
    let base_map = map.split('-').next().unwrap_or(map);
    for _ in 0..tries.max(1) {
        if !ctx.is_running() {
            break;
        }
        let _ = ctx.flash.call_bool(
            "joinMap",
            &[
                FlashArg::from(map),
                FlashArg::from(cell),
                FlashArg::from(pad),
            ],
        );
        let arrived = ctx.wait_until(5000, 200, || {
            ctx.bot.player_snapshot().map.eq_ignore_ascii_case(base_map)
        });
        ctx.wait_until(40_000, 250, || {
            !ctx.flash.call_bool("isMapLoading", &[]).unwrap_or(false)
        });
        if arrived {
            break;
        }
    }
}

/// Composes the classic `CmdJoin2` target: `Map` + `-` + `Room` (private room),
/// e.g. `[MapName]`=`sevencircles`, `[Room No.]`=`1e99` -> `sevencircles-1e99`
/// (non-numeric rooms are later normalized by [`normalize_join_map`]).
/// An empty or still-unresolved (`[var]`) room yields the plain map name, and a
/// room suffix already present on `map` is replaced rather than duplicated.
pub fn compose_join2_map(map: &str, room: &str) -> String {
    let map = map.trim();
    let room = room.trim();
    if room.is_empty() || room.contains('[') || room.contains(']') {
        return map.to_string();
    }
    let base = map.split('-').next().unwrap_or(map).trim();
    if base.is_empty() {
        return map.to_string();
    }
    format!("{base}-{room}")
}

/// Converts non-numeric private room suffixes (e.g. `1e99`, `spellcraft-a`)
/// into a private room number. The number is a deterministic hash of the
/// room label, NOT random: five party accounts using the same Room No.
/// placeholder must land in the same private room. The previous random
/// normalization silently split every account into its own room.
pub fn normalize_join_map(map: &str) -> String {
    if let Some((name, room)) = map.split_once('-')
        && !room.is_empty()
        && room.parse::<u32>().is_err()
    {
        let mut hash: u32 = 0x811c9dc5;
        for b in room.bytes() {
            hash ^= b as u32;
            hash = hash.wrapping_mul(0x01000193);
        }
        let room_num = 10000 + (hash % 89999);
        return format!("{name}-{room_num}");
    }
    map.to_string()
}

#[cfg(test)]
mod tests {
    use super::{compose_join2_map, normalize_join_map};

    #[test]
    fn join2_composes_private_room() {
        assert_eq!(compose_join2_map("sevencircles", "1e99"), "sevencircles-1e99");
        assert_eq!(compose_join2_map("yulgar", "12345"), "yulgar-12345");
        // Existing room suffix is replaced, not duplicated.
        assert_eq!(compose_join2_map("yulgar-9999", "12345"), "yulgar-12345");
        // Same non-numeric room label -> same room number on every
        // account (party members must share one private room).
        assert_eq!(normalize_join_map("icestormarena-1e99"), normalize_join_map("icestormarena-1e99"));
        assert_ne!(normalize_join_map("icestormarena-1e99"), "icestormarena-1e99");
        assert_eq!(normalize_join_map("yulgar-12345"), "yulgar-12345");
        // Empty / unresolved room -> plain map.
        assert_eq!(compose_join2_map("yulgar", ""), "yulgar");
        assert_eq!(compose_join2_map("yulgar", "[Room No.]"), "yulgar");
    }
}
