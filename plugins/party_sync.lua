-- Party Sync (plugin Lua, versi plugin engine sinkronisasi party)
--
-- Plugin ini dimuat di SETIAP tab akun. Logika sinkronisasi hidup di
-- file ini, jadi update cukup ganti file .lua tanpa build ulang aplikasi.
-- Syarat: aplikasi host yang mengekspos API `party` + `player.bot_pause`
-- (build Grimlite party-plugin). Di aplikasi lama tanpa API itu plugin
-- berhenti dengan pesan jelas di log.
--
-- Cara kerja:
-- 1. Tiap tab mendaftarkan dirinya ke registry party bersama
--    (party.register) dan memperbarui status (party.publish).
-- 2. Tiap tick plugin membaca party.snapshot(), mencari anggota paling
--    tertinggal (level terendah). Prioritas: fresh dulu, lalu mid,
--    lalu endgame.
-- 3. Kalau akun ini jauh di atas yang tertinggal, akun ini pause script
--    sendiri (player.bot_pause), join membantu (flash goTo) ke map/cell
--    anggota tertinggal, dan ikut menyerang. Begitu yang tertinggal
--    menyusul (selisih di bawah ambang), script dilanjutkan lagi.
-- 4. Delay anti-spam diatur lewat party.set_delays.
--
-- BATAS JUJUR: barrier fase yang MENGIKAT tetap ditegakkan CmdPartySync
-- di dalam script .gbot, karena barrier itu memblokir loop runner dari
-- dalam. Plugin berjalan di thread paralel: plugin bisa pause script
-- akun sendiri dan menarik akun membantu, tapi tidak bisa memblokir
-- command yang sedang berjalan di tengah (mis. Kill for items) dan
-- tidak menggantikan CmdPartySync/CmdAutoBank di script ultimate.

plugin = {
    name = "Party Sync",
    author = "Mas Mus",
    version = "1.0.0",
    description = "Sinkronisasi party 5 akun: prioritas fresh, help-join, delay anti-spam (butuh host API party)",
    tick_ms = 1000,
}

local warned_no_api = false
local we_paused = false
local last_help_target = nil
local delays_applied = false

local function cfg_text(id, default)
    local v = ui_state.get(id)
    if v == nil or v == "" then return default end
    return tostring(v)
end

local function cfg_num(id, default)
    local v = tonumber(ui_state.get(id))
    if v == nil then return default end
    return v
end

-- Keputusan murni (diuji dummy): anggota paling tertinggal yang perlu
-- dibantu akun ini, atau nil. members = tabel snapshot anggota grup.
function lagging_member(members, self_name, self_level, help_gap)
    local worst = nil
    for _, m in ipairs(members) do
        if m.name ~= self_name and m.level and m.level > 0
            and self_level - m.level >= help_gap
            and m.state ~= "berhenti" then
            if not worst or m.level < worst.level then worst = m end
        end
    end
    return worst
end

local function group_members(group_name)
    for _, g in ipairs(party.snapshot()) do
        if g.name == group_name then return g.members end
    end
    return {}
end

function on_tick()
    if party == nil or player.bot_pause == nil then
        if not warned_no_api then
            warned_no_api = true
            log("API party tidak ada di aplikasi ini. Pakai build host party-plugin, atau versi fitur bawaan.")
        end
        return
    end
    if not player.is_logged_in() then return end

    local group = cfg_text("group", "ultimate")
    local size = cfg_num("party_size", 5)
    local help_gap = cfg_num("help_gap", 5)

    if not delays_applied then
        delays_applied = true
        party.set_delays(cfg_num("delay_command", 700),
                         cfg_num("delay_request", 1500),
                         cfg_num("delay_jitter", 400))
    end

    party.register(group, size)
    party.publish()

    local target = lagging_member(group_members(group),
        player.username(), player.level(), help_gap)

    if target then
        if player.bot_running() and not player.bot_paused() then
            player.bot_pause(true)
            we_paused = true
        end
        if last_help_target ~= target.name or player.map() ~= target.map then
            log("Join membantu " .. target.name .. " (level " .. target.level ..
                ") di " .. target.map .. "/" .. target.cell)
            flash.call("goTo", target.name)
            last_help_target = target.name
        end
        player.attack("*")
    else
        last_help_target = nil
        if we_paused then
            player.bot_pause(false)
            we_paused = false
            log("Yang tertinggal sudah menyusul, script dilanjutkan.")
        end
    end
end

function ui()
    return {
        { type = "card", title = "Party Sync (plugin)", items = {
            { type = "label", text = "Plugin harus dimuat di semua tab akun. Barrier fase tetap butuh CmdPartySync di script .gbot.", muted = true },
            { type = "input", id = "group", hint = "nama grup", default = "ultimate" },
            { type = "input", id = "party_size", hint = "ukuran party (maks 5)", default = "5" },
            { type = "input", id = "help_gap", hint = "selisih level mulai membantu", default = "5" },
            { type = "input", id = "delay_command", hint = "delay antar command (ms)", default = "700" },
            { type = "input", id = "delay_request", hint = "delay sebelum request quest/join (ms)", default = "1500" },
            { type = "input", id = "delay_jitter", hint = "jitter acak (ms)", default = "400" },
        } },
    }
end
