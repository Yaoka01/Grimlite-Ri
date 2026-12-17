ULTIMATE FRESH F2P - PROGRES AKUN BARU AQW SAMPAI ENDGAME
==========================================================

CARA PAKAI
1. Semua file .gbot dalam paket ini harus berada dalam SATU folder yang sama
   (master memanggil file fase lewat CmdLoadBot).
2. Buka 00-ULTIMATE-FreshF2P.gbot di editor script, isi placeholder:
   - PlayerClass1 = class farming AoE kamu
   - PlayerClass2 = class soloing kamu
   - Room No.     = nomor room privat (bawaan 1e99)
   Placeholder yang sama ada di tiap file fase bila file fase dijalankan sendiri.
3. Load 00-ULTIMATE-FreshF2P.gbot, Start Bot. Fase yang sudah beres dilewati
   otomatis oleh pengondisian (cek level, item, status quest, rank faction).
4. Ulangi tiap hari: daily Lord of Order dan daily/weekly ultra adalah timer,
   tidak bisa dipercepat oleh script.

KENAPA PAKET PER FASE, BUKAN SATU FILE
Satu file raksasa akan sulit dirawat dan satu fase yang macet mengunci semua.
Master 00 merantai fase 01-08; tiap fase bisa juga dijalankan sendiri.

URUTAN FASE DAN SYARATNYA
01 Leveling
   - Level <75: farming shadowbattleon dengan quest medal 9421
     (Shadow Hunt Medal, 4.000 XP), 9422 (Mega Shadow Hunt Medal,
     8.000 XP), dan Early Autopsy 9423. Ketiga ID terverifikasi dari
     packet tryQuestComplete pengguna 2026-12-18; accept/complete/
     ambil ulang tiap putaran. Early Autopsy bukan prasyarat medal.
     ID 9424-9426 belum dipakai (belum terverifikasi packet).
   - Akun pembantu 75+: menunggu di barrier lalu help-join ikut kill.
   - Level 75+: icestormarena cell r3c, quest Warlord Icewing 6628-6632.
02 Blade of Awe (quest 2933-2937)
   - Farm lima bahan. Merge di museum (Valencia) MANUAL.
   - Rank 6 Blade of Awe membuka Mana Vamp / Health Vamp dan Awethur +15%.
03 Scarlet Sorceress
   - Story hedgemaze + towerofmirrors (quest 5298-5332), farm Blood
     Sorceress dari Scarletta, tukar Scarlet Sorceress quest 6236 di level 50.
   - Jangan accept quest 6236 sebelum Blood Sorceress ada di inventory.
04 Daily Lord of Order (quest 7156-7165)
   - Mulai level 50, 10 hari minimum, time-gated.
   - Script menerima quest hari ini; pengerjaannya memakai script LOO
     bawaan Grimlite atau manual. Final butuh story Chaos selesai.
05 StoneCrusher
   - Rank 10 Arcangrove (quest 794-801), Mythsong (beehive 4829),
     Brightoak (4472). Beli Shaman Armor dan Earth's Song Token.
   - Merge di gaiazor MANUAL.
06 ArchPaladin (quest 5463-5470)
   - Farm item quest, turn-in di darkthronehub. Ulangi sampai quest
     terakhir Sacred Magic: Eden selesai.
07 Abezeth dan Apotheosis
   - Level 80: Celestial Arena quest 6013-6042, merge Burning Blade of
     Abezeth (+30%) MANUAL di Celestial Champion shop.
   - Level 95: daily Ultra Ezrajal/Warden/Engineer quest 8152-8154 untuk
     Exalted Apotheosis (+51%), minimum 24 hari, BUTUH PARTY.
08 Endgame timers
   - Checklist class dan timer: weekly Drakath (Chaos Avenger 4 minggu),
     Legion Revenant, Void Highlord, Arcana Invoker terakhir.
   - Ultra boss butuh party dan peran class; tidak di-script solo.
   - LightCaster hanya bila AC tersedia (jalur LightMage 1.000 AC).
   - Scroll of Enrage: stok dari spellcraft, Rank 5 SpellCrafting.

YANG MANUAL / PARTY (sengaja tidak diotomatiskan)
- Merge Blade of Awe, StoneCrusher, Burning Blade of Abezeth.
- Daily Lord of Order: pengerjaan quest hariannya (script LOO bawaan).
- Semua Ultra boss, termasuk daily Exalted Apotheosis.
- Story 13 Lords of Chaos: gerbang beberapa endgame, belum ada script-nya
  di paket ini; kerjakan manual di sela fase tengah.

BATAS JUJUR
- Script belum dijalankan ke akun AQW asli; validasi offline saja
  (parse 0 unknown, label dan pengondisian diperiksa).
- ID quest yang dipakai hanya yang terverifikasi. Shadowbattleon medal
  adalah satu-satunya placeholder capture.
- Risiko ban ToS AQW untuk botting berlaku seperti biasa.
