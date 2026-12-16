//! Misc commands: Delay, Label, GotoLabel, Index, Packet, Int, SetVar, Log, Provoke, SetFPS, Stop, Restart
//! (aligned with Grimlite-Li `Grimoire/Botting/Commands/Misc/`).

use super::CommandContext;
use crate::gbot::{BotCommand, BotConfig, IndexOp, IntOp, resolve_gbot_path};
use crate::host::FlashArg;
use crate::runner::BotCallFrame;
use std::sync::atomic::Ordering;

pub fn execute(ctx: &mut CommandContext<'_>, cmd: &BotCommand) -> usize {
    match cmd {
        BotCommand::Delay { ms } => {
            ctx.sleep(*ms);
        }
        BotCommand::Label { .. } | BotCommand::Blank { .. } => {}
        BotCommand::GotoLabel { name } => {
            let target = ctx.resolve(name);
            if let Some(pos) = ctx.config.commands.iter().position(|c| {
                matches!(c, BotCommand::Label { name: n } if n.eq_ignore_ascii_case(&target))
            }) {
                return pos;
            }
        }
        BotCommand::Index { index, op } => {
            let n = (*index).max(0) as usize;
            return match op {
                IndexOp::Up => ctx.idx.saturating_sub(n),
                IndexOp::Down => (ctx.idx + n).min(ctx.config.commands.len()),
                IndexOp::Goto => n.min(ctx.config.commands.len()),
            };
        }
        BotCommand::Int { name, value, op } => {
            let entry = ctx.vars.ints.entry(name.clone()).or_insert(0);
            match op {
                IntOp::Set => *entry = *value,
                IntOp::Add => *entry += *value,
                IntOp::Sub => *entry -= *value,
            }
        }
        BotCommand::SetVar { name, value } => {
            let resolved = ctx.resolve(value);
            ctx.vars.strings.insert(name.clone(), resolved);
        }
        BotCommand::Log { text, debug } => {
            if text.contains("{CLEAR}") {
                if *debug {
                    ctx.bot.logs.clear_debug();
                } else {
                    ctx.bot.logs.clear_script();
                }
            } else {
                let msg = format_log_text(ctx, text);
                if *debug {
                    ctx.bot.logs.push_debug(msg);
                } else {
                    ctx.bot.logs.push_script(&msg);
                    ctx.bot.logs.push_debug(format!("[Script] {msg}"));
                }
            }
        }
        BotCommand::Stop => {
            ctx.running.store(false, Ordering::Release);
            return ctx.idx;
        }
        BotCommand::Restart => {
            return 0;
        }
        BotCommand::Provoke { enabled } => {
            let mut opts = ctx.bot.options.get();
            opts.provoke_monsters = *enabled;
            ctx.bot.apply_live_options(opts);
        }
        BotCommand::SetFPS { fps } => {
            let mut opts = ctx.bot.options.get();
            opts.fps = *fps;
            ctx.bot.apply_options(opts);
        }
        BotCommand::Logout => {
            let _ = ctx.flash.call_bool("logout", &[]);
            ctx.sleep(500);
        }
        BotCommand::Beep { times } => {
            let count = (*times).clamp(1, 50);
            for _ in 0..count {
                if !ctx.is_running() {
                    break;
                }
                play_alert_sound();
                ctx.sleep(250);
            }
        }
        BotCommand::GotoPlayer { player_name } => {
            let target = ctx.resolve(player_name);
            if !target.trim().is_empty() {
                let _ = ctx
                    .flash
                    .call_bool("goTo", &[FlashArg::from(target.trim())]);
                ctx.sleep(500);
                ctx.wait_until(40_000, 250, || {
                    !ctx.flash.call_bool("isMapLoading", &[]).unwrap_or(false)
                });
            }
        }
        BotCommand::ClearTemp => {
            ctx.vars.ints.clear();
            ctx.vars.strings.clear();
        }
        BotCommand::ClientMessage {
            message,
            is_warning,
        } => {
            let msg = ctx.resolve(message);
            let msg_type = if *is_warning { "warning" } else { "server" };
            let _ = ctx.flash.call_game_function(
                "chatF.pushMsg",
                &[
                    FlashArg::from(msg_type),
                    FlashArg::from(msg.as_str()),
                    FlashArg::from("SERVER"),
                    FlashArg::from(""),
                    FlashArg::from(""),
                    FlashArg::from("0"),
                ],
            );
        }
        BotCommand::LoadMap { swf } => {
            let file = ctx.resolve(swf);
            let trimmed = file.trim();
            if !trimmed.is_empty() {
                let _ = ctx
                    .flash
                    .call_game_function("world.loadMap", &[FlashArg::from(trimmed)]);
                ctx.sleep(1000);
            }
        }
        BotCommand::LoadBot {
            bot_file_name,
            bot_file_path,
            pass_drop_list,
            pass_skill_preset,
        } => {
            let file_path = ctx.resolve(bot_file_path);
            let file_name = ctx.resolve(bot_file_name);
            let loaded = if let Some(resolved_path) =
                resolve_gbot_path(&file_path, &file_name, ctx.current_bot_dir.as_deref())
            {
                match std::fs::read_to_string(&resolved_path) {
                    Ok(raw) => {
                        let display = resolved_path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("bot.gbot")
                            .to_string();
                        let dir = resolved_path.parent().map(std::path::Path::to_path_buf);
                        Some((display, raw, dir))
                    }
                    Err(e) => {
                        ctx.bot.logs.push_debug(format!(
                            "[Bot] LoadBot read error ({}): {e}",
                            resolved_path.display()
                        ));
                        None
                    }
                }
            } else if let Some((display, raw)) =
                ctx.bot.runner.lookup_bundled_bot(&file_path, &file_name)
            {
                Some((display, raw.to_string(), None))
            } else {
                ctx.bot.logs.push_debug(format!(
                    "[Bot] LoadBot file not found: `{}` ({})",
                    file_name.trim(),
                    file_path.trim()
                ));
                None
            };

            if let Some((display_name, raw, new_dir)) = loaded {
                match BotConfig::from_gbot_json(&raw) {
                    Ok(new_cfg) if !new_cfg.commands.is_empty() => {
                        let caller_name = ctx.bot.runner.loaded_name();
                        let next_cfg = merge_sub_bot_config(
                            ctx.config,
                            new_cfg,
                            *pass_drop_list,
                            *pass_skill_preset,
                        );
                        if !(*pass_skill_preset && !ctx.config.skills.is_empty()) {
                            ctx.active_skill_set.clear();
                        }
                        ctx.call_stack.push(BotCallFrame {
                            name: caller_name,
                            config: ctx.config.clone(),
                            resume_idx: ctx.idx + 1,
                            bot_dir: ctx.current_bot_dir.clone(),
                        });
                        *ctx.config = next_cfg;
                        *ctx.current_bot_dir = new_dir;
                        *ctx.skill_cursor = 0;
                        ctx.bot
                            .runner
                            .sync_active_sub_bot(display_name.clone(), ctx.config.clone());
                        ctx.bot.options.sync_from_bot_config(ctx.config);
                        if !ctx.config.quests.is_empty() {
                            crate::commands::quest::accept_all_quests_first(
                                ctx.bot,
                                ctx.flash,
                                ctx.running,
                                &ctx.config.quests,
                            );
                        }
                        ctx.bot.logs.push_debug(format!(
                            "[Bot] Loaded sub-bot `{display_name}` (stack depth {})",
                            ctx.call_stack.len()
                        ));
                        return 0;
                    }
                    Ok(_) => {
                        ctx.bot.logs.push_debug(format!(
                            "[Bot] LoadBot skipped empty bot `{display_name}`"
                        ));
                    }
                    Err(e) => {
                        ctx.bot.logs.push_debug(format!(
                            "[Bot] LoadBot parse error (`{display_name}`): {e}"
                        ));
                    }
                }
            }
        }
        BotCommand::Return => {
            if let Some(frame) = pop_return_frame(ctx.call_stack) {
                let resume_idx = frame.resume_idx.min(frame.config.commands.len());
                let restored_name = frame.name.clone();
                *ctx.config = frame.config;
                *ctx.current_bot_dir = frame.bot_dir;
                ctx.active_skill_set.clear();
                *ctx.skill_cursor = 0;
                ctx.bot
                    .runner
                    .sync_active_sub_bot(restored_name.clone(), ctx.config.clone());
                ctx.bot.options.sync_from_bot_config(ctx.config);
                if !ctx.config.quests.is_empty() {
                    crate::commands::quest::accept_all_quests_first(
                        ctx.bot,
                        ctx.flash,
                        ctx.running,
                        &ctx.config.quests,
                    );
                }
                ctx.bot.logs.push_debug(format!(
                    "[Bot] Returned to `{restored_name}` at index {resume_idx} (stack depth {})",
                    ctx.call_stack.len()
                ));
                return resume_idx;
            } else {
                ctx.bot
                    .logs
                    .push_debug("[Bot] Return ignored (no parent bot on call stack)");
            }
        }
        BotCommand::SpecialHandler { zone, mode } => {
            let resolved = ctx.resolve(zone);
            if !resolved.trim().is_empty() {
                ctx.bot.special_handler.set_from_script(&resolved, *mode);
            }
        }
        BotCommand::Packet {
            packet,
            to_client,
            spam_times,
            delay_ms,
        } => {
            let count = (*spam_times).max(1);
            for i in 0..count {
                if !ctx.is_running() {
                    break;
                }
                let resolved = resolve_packet_placeholders(ctx, packet);
                let res = if *to_client {
                    ctx.bot.capture.send_to_client(&resolved)
                } else {
                    ctx.bot.capture.send_to_server(&resolved)
                };
                if let Err(e) = res {
                    ctx.bot.logs.push_debug(format!("[Packet Cmd] {e}"));
                    break;
                }
                if i + 1 < count && *delay_ms > 0 {
                    ctx.sleep(*delay_ms);
                }
            }
        }
        BotCommand::Packet2 { packet, delay_ms } => {
            let resolved = resolve_packet_placeholders(ctx, packet);
            if let Err(e) = ctx.bot.capture.send_to_server(&resolved) {
                ctx.bot.logs.push_debug(format!("[Packet2 Cmd] {e}"));
            }
            if *delay_ms > 0 {
                ctx.sleep(*delay_ms);
            }
        }
        BotCommand::BackgroundPacket {
            label,
            packet,
            delay_ms,
            stop,
        } => {
            let key = ctx.resolve(label);
            if *stop {
                ctx.bot.background_packets.stop(&key);
                ctx.bot
                    .logs
                    .push_debug(format!("[BackgroundPacket] Stopped [{key}]"));
            } else {
                // `[var]` placeholders resolve once here; `{ROOM_ID}`-style
                // placeholders re-resolve on every send inside the task.
                let resolved = ctx.resolve(packet);
                ctx.bot.background_packets.start(
                    &key,
                    resolved,
                    *delay_ms,
                    ctx.bot.capture.clone(),
                    ctx.bot.state.clone(),
                    ctx.bot.logs.clone(),
                    ctx.bot.runner.running_flag(),
                );
                ctx.bot.logs.push_debug(format!(
                    "[BackgroundPacket] Started [{key}] every {} ms",
                    (*delay_ms).max(50)
                ));
            }
        }
        BotCommand::BotDelay { delay } => {
            let resolved = ctx.resolve(delay);
            match parse_bot_delay_ms(&resolved) {
                Some(ms) => {
                    ctx.config.bot_delay = ms;
                    ctx.bot.runner.set_bot_delay(ms);
                }
                None => ctx.bot.logs.push_debug(format!(
                    "[Bot] BotDelay2 skipped: invalid delay `{resolved}` (raw `{delay}`)"
                )),
            }
        }
        BotCommand::StopWithMessage { message } => {
            let msg = ctx.resolve(message);
            ctx.bot.logs.push_script(&msg);
            ctx.bot
                .logs
                .push_debug(format!("[Bot] Stopped by script: {msg}"));
            ctx.running.store(false, Ordering::Release);
            return ctx.idx;
        }
        BotCommand::Follow { player_name } => {
            // Li's follow loop (goto + kill) bounded to one goto + one
            // attack pass so the script keeps control of its own loop.
            let target = ctx.resolve(player_name);
            let target = target.trim();
            if !target.is_empty() {
                let in_map = ctx
                    .flash
                    .call_json::<Vec<String>>("playersInMap", &[])
                    .unwrap_or_default()
                    .iter()
                    .any(|p| p.eq_ignore_ascii_case(target));
                if !in_map {
                    let _ = ctx.flash.call_bool("goTo", &[FlashArg::from(target)]);
                    ctx.sleep(500);
                    ctx.wait_until(40_000, 250, || {
                        !ctx.flash.call_bool("isMapLoading", &[]).unwrap_or(false)
                    });
                }
                let _ = ctx.flash.call_bool("attackMonster", &[FlashArg::from("*")]);
            }
        }
        BotCommand::ChangeCosmetic { guild, text } => {
            let value = ctx.resolve(text);
            let value = value.trim();
            if *guild {
                let formatted = if value.is_empty() {
                    String::new()
                } else {
                    format!("< {value} >")
                };
                let _ = ctx.flash.call_bool(
                    "setGameObject",
                    &[
                        FlashArg::from("world.myAvatar.pMC.pname.tg.text"),
                        FlashArg::from(formatted.as_str()),
                    ],
                );
            } else if !value.is_empty() {
                let _ = ctx.flash.call_bool(
                    "setGameObject",
                    &[
                        FlashArg::from("world.myAvatar.pMC.pname.ti.text"),
                        FlashArg::from(value),
                    ],
                );
                let _ = ctx.flash.call_bool(
                    "setGameObject",
                    &[
                        FlashArg::from("ui.mcPortrait.strName.text"),
                        FlashArg::from(value),
                    ],
                );
            }
        }
        BotCommand::PacketDelay {
            packet,
            to_client,
            delay_ms,
        } => {
            if *delay_ms > 0 {
                ctx.sleep(*delay_ms);
            }
            let resolved = resolve_packet_placeholders(ctx, packet);
            let res = if *to_client {
                ctx.bot.capture.send_to_client(&resolved)
            } else {
                ctx.bot.capture.send_to_server(&resolved)
            };
            if let Err(e) = res {
                ctx.bot.logs.push_debug(format!("[PacketDelay Cmd] {e}"));
            }
        }
        BotCommand::PacketSpamToggle {
            enabled,
            packet,
            delay_ms,
        } => {
            let resolved = resolve_packet_placeholders(ctx, packet);
            let on = enabled.unwrap_or_else(|| !ctx.bot.spammer.is_running());
            if on {
                if !resolved.trim().is_empty() {
                    ctx.bot.spammer.set_packets(vec![resolved]);
                }
                if *delay_ms > 0 {
                    ctx.bot.spammer.set_delay_ms(*delay_ms);
                }
                ctx.bot
                    .spammer
                    .start(ctx.bot.capture.clone(), ctx.bot.logs.clone());
            } else {
                ctx.bot.spammer.stop();
            }
        }
        BotCommand::Int2 { name, value } => {
            let resolved = ctx.resolve(value);
            match resolved.trim().parse::<i32>() {
                Ok(n) => {
                    ctx.vars.ints.insert(name.clone(), n);
                }
                Err(_) => ctx.bot.logs.push_debug(format!(
                    "[Int2] skipped: value `{resolved}` for [{name}] is not an int"
                )),
            }
        }
        BotCommand::MoveToCell2 {
            cell,
            pad,
            target,
            stop,
            max_cell,
        } => {
            if *stop {
                ctx.bot
                    .logs
                    .push_debug("[MoveToCell2] cell jump stopped".to_string());
            } else {
                // Bounded version of Li's background cell-jump: rotate the
                // listed cells until a monster is available (or one full
                // rotation), so the script regains control afterwards.
                let cells: Vec<String> = ctx
                    .resolve(cell)
                    .split(',')
                    .map(|c| c.trim().to_string())
                    .filter(|c| !c.is_empty())
                    .collect();
                let pads: Vec<String> = ctx
                    .resolve(pad)
                    .split(',')
                    .map(|c| c.trim().to_string())
                    .collect();
                let monster = ctx.resolve(target);
                let monster = if monster.trim().is_empty() {
                    "*".to_string()
                } else {
                    monster.trim().to_string()
                };
                let limit = (*max_cell).max(1) as usize;
                for (i, c) in cells.iter().take(limit).enumerate() {
                    if !ctx.is_running() {
                        break;
                    }
                    if ctx
                        .flash
                        .call_bool("isMonsterAvailable", &[FlashArg::from(monster.as_str())])
                        .unwrap_or(false)
                    {
                        break;
                    }
                    let p = pads.get(i).map(String::as_str).unwrap_or("Left");
                    let _ = ctx
                        .flash
                        .call_bool("moveToCell", &[FlashArg::from(c.as_str()), FlashArg::from(p)]);
                    ctx.sleep(ctx.config.bot_delay.max(50));
                }
            }
        }
        BotCommand::TauntCycle { start, .. } => {
            // No taunt-cycle subsystem in this engine; parse-compatible
            // and logged honestly instead of pretending it ran.
            ctx.bot.logs.push_debug(format!(
                "[TauntCycle] not supported by this engine, skipped ({} requested)",
                if *start { "start" } else { "stop" }
            ));
        }
        BotCommand::Unknown { type_name, .. } => {
            ctx.bot
                .logs
                .push_debug(format!("[Bot] Skipping unsupported command: {type_name}"));
        }
        _ => {}
    }
    ctx.idx + 1
}

/// Resolves Grimlite-Li `CmdLog` tokens (`{USERNAME}`, `{MAP}`, `{GOLD}`, `{LEVEL}`, `{CELL}`,
/// `{PAD}`, `{HEALTH}`, `{MANA}`, `{TIME}`, `{TIME: 12}`, `{TIME: 24}`, `{ITEM: ...}`, `{ITEM MAX: ...}`, `{INT VALUE: ...}`).
fn format_log_text(ctx: &CommandContext<'_>, raw: &str) -> String {
    let snap = ctx.bot.player_snapshot();
    let room_id = ctx.bot.state.room_id().to_string();
    let now = chrono::Local::now();

    let mut out = ctx.resolve(raw);
    out = out
        .replace("{USERNAME}", &snap.username)
        .replace("{MAP}", &snap.map)
        .replace("{ROOM_ID}", &room_id)
        .replace("{ROOM_NUM}", &room_id)
        .replace("{GOLD}", &snap.gold.to_string())
        .replace("{LEVEL}", &snap.level.to_string())
        .replace("{CELL}", &snap.cell)
        .replace("{PAD}", &snap.pad)
        .replace("{HEALTH}", &snap.hp.to_string())
        .replace("{MANA}", &snap.mp.to_string())
        .replace("{TIME: 12}", &now.format("%I:%M:%S %p").to_string())
        .replace("{TIME: 24}", &now.format("%H:%M:%S").to_string())
        .replace("{TIME}", &now.format("%H:%M:%S").to_string());

    // Replace parameterized tokens: {ITEM: name}, {ITEM MAX: name}, {INT VALUE: key}
    out = replace_param_token(&out, "{ITEM:", |name| {
        ctx.bot
            .state
            .inventory_list()
            .into_iter()
            .find(|it| it.name.eq_ignore_ascii_case(name))
            .map(|it| it.qty)
            .unwrap_or(0)
            .to_string()
    });
    out = replace_param_token(&out, "{ITEM MAX:", |name| {
        ctx.flash
            .call_json::<Vec<serde_json::Value>>("getGameObject", &[FlashArg::from("world.myAvatar.items")])
            .ok()
            .and_then(|items| {
                items.into_iter().find_map(|it| {
                    let sname = it.get("sName").and_then(|v| v.as_str())?;
                    if sname.eq_ignore_ascii_case(name) {
                        it.get("iStk").and_then(|v| v.as_i64())
                    } else {
                        None
                    }
                })
            })
            .unwrap_or(0)
            .to_string()
    });
    out = replace_param_token(&out, "{INT VALUE:", |key| {
        ctx.vars.ints.get(key).copied().unwrap_or(0).to_string()
    });

    out
}

fn replace_param_token(input: &str, prefix: &str, lookup: impl Fn(&str) -> String) -> String {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;
    let prefix_upper = prefix.to_ascii_uppercase();
    while let Some(pos) = rest.to_ascii_uppercase().find(&prefix_upper) {
        result.push_str(&rest[..pos]);
        let after = &rest[pos + prefix.len()..];
        if let Some(end) = after.find('}') {
            let arg = after[..end].trim();
            result.push_str(&lookup(arg));
            rest = &after[end + 1..];
        } else {
            result.push_str(&rest[pos..]);
            return result;
        }
    }
    result.push_str(rest);
    result
}

const ALERT_BEEP_WAV: &[u8] = include_bytes!("../../assets/beep.wav");

/// Plays the embedded `beep.wav` alert sound cross-platform (macOS, Windows, Linux, Android)
/// via `cpal`, falling back to terminal bell `\x07` if no audio output device is available.
fn play_alert_sound() {
    std::thread::Builder::new()
        .name("grimlite-beep".into())
        .spawn(|| {
            if !play_wav_cpal(ALERT_BEEP_WAV) {
                print!("\x07");
            }
        })
        .ok();
}

fn parse_pcm16_mono_wav(bytes: &[u8]) -> Option<(u32, Vec<f32>)> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let sample_rate = u32::from_le_bytes(bytes[24..28].try_into().ok()?);
    let bits_per_sample = u16::from_le_bytes(bytes[34..36].try_into().ok()?);
    if sample_rate == 0 || bits_per_sample != 16 {
        return None;
    }
    let samples = bytes[44..]
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
        .collect();
    Some((sample_rate, samples))
}

fn play_wav_cpal(wav_bytes: &[u8]) -> bool {
    use cpal::SampleFormat;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let Some((src_rate, samples)) = parse_pcm16_mono_wav(wav_bytes) else {
        return false;
    };
    if samples.is_empty() {
        return false;
    }

    let host = cpal::default_host();
    let Some(device) = host.default_output_device() else {
        return false;
    };
    let Ok(supported) = device.default_output_config() else {
        return false;
    };

    let sample_format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let dst_rate = config.sample_rate.0.max(1);
    let channels = config.channels as usize;
    let total_dst_frames = ((samples.len() as u64 * dst_rate as u64) / src_rate as u64) as usize;
    if total_dst_frames == 0 || channels == 0 {
        return false;
    }

    let cursor = Arc::new(AtomicUsize::new(0));
    let samples = Arc::new(samples);

    let sample_at = move |samples: &[f32], frame: usize| -> f32 {
        if frame >= total_dst_frames {
            return 0.0;
        }
        let src_pos = (frame as f64 * src_rate as f64) / dst_rate as f64;
        let idx = src_pos as usize;
        let frac = (src_pos - idx as f64) as f32;
        let s0 = samples.get(idx).copied().unwrap_or(0.0);
        let s1 = samples.get(idx + 1).copied().unwrap_or(s0);
        s0 + (s1 - s0) * frac
    };

    let stream = match sample_format {
        SampleFormat::F32 => {
            let cur = Arc::clone(&cursor);
            let samp = Arc::clone(&samples);
            device.build_output_stream(
                &config,
                move |out: &mut [f32], _| {
                    let start = cur.fetch_add(out.len() / channels, Ordering::Relaxed);
                    for (f, frame) in out.chunks_mut(channels).enumerate() {
                        let v = sample_at(&samp, start + f);
                        frame.fill(v);
                    }
                },
                |_| {},
                None,
            )
        }
        SampleFormat::I16 => {
            let cur = Arc::clone(&cursor);
            let samp = Arc::clone(&samples);
            device.build_output_stream(
                &config,
                move |out: &mut [i16], _| {
                    let start = cur.fetch_add(out.len() / channels, Ordering::Relaxed);
                    for (f, frame) in out.chunks_mut(channels).enumerate() {
                        let v = (sample_at(&samp, start + f).clamp(-1.0, 1.0) * 32767.0) as i16;
                        frame.fill(v);
                    }
                },
                |_| {},
                None,
            )
        }
        SampleFormat::U16 => {
            let cur = Arc::clone(&cursor);
            let samp = Arc::clone(&samples);
            device.build_output_stream(
                &config,
                move |out: &mut [u16], _| {
                    let start = cur.fetch_add(out.len() / channels, Ordering::Relaxed);
                    for (f, frame) in out.chunks_mut(channels).enumerate() {
                        let v = ((sample_at(&samp, start + f).clamp(-1.0, 1.0) * 0.5 + 0.5)
                            * 65535.0) as u16;
                        frame.fill(v);
                    }
                },
                |_| {},
                None,
            )
        }
        _ => return false,
    };

    let Ok(stream) = stream else {
        return false;
    };
    if stream.play().is_err() {
        return false;
    }

    let duration_ms = ((samples.len() as u64 * 1000) / src_rate as u64).max(50) + 40;
    std::thread::sleep(std::time::Duration::from_millis(duration_ms));
    true
}

/// Parses a runtime-resolved `CmdBotDelay2` delay in milliseconds.
/// Accepts integer or float strings (`"10"`, `"500"`); rejects empty,
/// unresolved (`[var]`), negative, and absurd (> 60 s) values.
pub fn parse_bot_delay_ms(resolved: &str) -> Option<u64> {
    let value: f64 = resolved.trim().parse().ok()?;
    if !value.is_finite() || !(0.0..=60_000.0).contains(&value) {
        return None;
    }
    Some(value.round() as u64)
}

/// Removes literal `\n` / `\r` escape sequences (and real CR/LF) embedded in
/// classic script packets, e.g. `%xt%zm%getMapItem%474870%5592%\n`.
pub fn clean_packet_text(raw: &str) -> String {
    raw.replace("\\n", "")
        .replace("\\r", "")
        .replace(['\n', '\r'], "")
}

/// Resolves Grimlite-Li packet placeholders: `{ROOM_ID}`, `{ROOM_NUMBER}`, `PLAYERNAME`, `{GETMAP}`.
fn resolve_packet_placeholders(ctx: &CommandContext<'_>, raw: &str) -> String {
    let snap = ctx.bot.player_snapshot();
    let room_id = ctx.bot.state.room_id().to_string();
    let mut text = clean_packet_text(&ctx.resolve(raw));
    text = text
        .replace("{ROOM_ID}", &room_id)
        .replace("{ROOM_NUMBER}", &room_id)
        .replace("PLAYERNAME", &snap.username)
        .replace("{GETMAP}", &snap.map);
    while text.contains("--") {
        text = text.replace("--", "-");
    }
    text
}

/// Merges inherited drops & optional skill preset from caller config into loaded sub-bot config,
/// matching Grimlite-Li `CmdLoadBot.Execute`.
fn merge_sub_bot_config(
    caller: &BotConfig,
    mut sub: BotConfig,
    pass_drop_list: bool,
    pass_skill_preset: bool,
) -> BotConfig {
    if pass_skill_preset && !caller.skills.is_empty() {
        sub.skills = caller.skills.clone();
    }
    if pass_drop_list {
        for drop in &caller.drops {
            if !sub.drops.iter().any(|d| d.eq_ignore_ascii_case(drop)) {
                sub.drops.push(drop.clone());
            }
        }
    }
    sub
}

fn pop_return_frame(call_stack: &mut Vec<BotCallFrame>) -> Option<BotCallFrame> {
    while let Some(frame) = call_stack.pop() {
        if !frame.config.commands.is_empty() {
            return Some(frame);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gbot::SkillEntry;

    #[test]
    fn merge_sub_bot_preserves_drops_and_optional_skills() {
        let mut caller = BotConfig::default();
        caller.drops = vec!["Treasure Potion".into(), "Gold Voucher".into()];
        caller.skills = vec![SkillEntry {
            text: "1".into(),
            index: "1".into(),
            ..Default::default()
        }];

        let mut sub = BotConfig::default();
        sub.drops = vec!["gold voucher".into(), "Unidentified 13".into()];
        sub.skills = vec![SkillEntry {
            text: "2".into(),
            index: "2".into(),
            ..Default::default()
        }];

        let merged_keep_drops = merge_sub_bot_config(&caller, sub.clone(), true, false);
        assert_eq!(merged_keep_drops.drops.len(), 3);
        assert_eq!(merged_keep_drops.skills[0].index, "2");

        let merged_pass_skills = merge_sub_bot_config(&caller, sub, false, true);
        assert_eq!(merged_pass_skills.drops.len(), 2);
        assert_eq!(merged_pass_skills.skills[0].index, "1");
    }

    #[test]
    fn cleans_literal_newline_escapes_from_packets() {
        assert_eq!(
            clean_packet_text(r"%xt%zm%getMapItem%474870%5592%\n"),
            "%xt%zm%getMapItem%474870%5592%"
        );
        assert_eq!(
            clean_packet_text(r"%xt%zm%getQuests%1%7156%\n7157%"),
            "%xt%zm%getQuests%1%7156%7157%"
        );
        assert_eq!(clean_packet_text("%xt%zm%aggroMon%1%2%"), "%xt%zm%aggroMon%1%2%");
    }

    #[test]
    fn parses_bot_delay_values() {
        assert_eq!(parse_bot_delay_ms("10"), Some(10));
        assert_eq!(parse_bot_delay_ms(" 500 "), Some(500));
        assert_eq!(parse_bot_delay_ms("[Delay]"), None);
        assert_eq!(parse_bot_delay_ms(""), None);
        assert_eq!(parse_bot_delay_ms("-5"), None);
        assert_eq!(parse_bot_delay_ms("999999"), None);
    }

    #[test]
    fn pops_non_empty_return_frame() {
        let mut stack = vec![
            BotCallFrame {
                name: "parent.gbot".into(),
                config: BotConfig {
                    commands: vec![BotCommand::Return],
                    ..Default::default()
                },
                resume_idx: 3,
                bot_dir: None,
            },
            BotCallFrame {
                name: "empty.gbot".into(),
                config: BotConfig::default(),
                resume_idx: 1,
                bot_dir: None,
            },
        ];
        let popped = pop_return_frame(&mut stack).expect("pop valid parent");
        assert_eq!(popped.name, "parent.gbot");
        assert_eq!(popped.resume_idx, 3);
        assert!(stack.is_empty());
    }
}
