ULTIMATE FRESH F2P - VARIAN PARTY 5 AKUN
========================================

Cara pakai:
1. Buka Grimlite GUI Android, buat 5 tab akun, login tiap akun di tab-nya.
2. Di tiap tab, load file 00-ULTIMATE-FreshF2P.gbot yang sama.
   Semua file fase 01-08 harus satu folder dengan file master.
3. Isi placeholder PlayerClass1, PlayerClass2, dan Room No. di file master
   (sama di kelima akun, Room No. harus sama supaya satu room privat).
4. Start Bot di kelima tab. Urutan start bebas: akun yang sampai duluan di
   barrier sebelum fase akan menunggu sampai kelimanya sampai.
5. Pantau menu Party di GUI: status tiap akun, fase/barrier, siapa yang
   ditunggu, map/cell, dan error terakhir.

Perilaku sinkronisasi:
- Barrier ada sebelum tiap fase (sebelum-fase-01 sampai sebelum-fase-08)
  dan di akhir putaran (selesai-putaran).
- Akun disconnect atau bot berhenti: grup tetap menunggu, statusnya tampil
  merah di menu Party. Grup tidak jalan terus diam-diam.
- Timeout 1800 detik hanya menandai error dan log, tidak melepas barrier.
- Kalau memang harus lanjut tanpa satu akun, tekan Lepas paksa di menu
  Party. Akun yang tertinggal akan menunggu di barrier berikutnya.
- Kelima akun harus dalam satu aplikasi (5 tab). Barrier tidak bekerja
  antar HP atau antar aplikasi terpisah.

Catatan:
- Daily Lord of Order dan timer ultra tetap time-gated, tidak bisa
  dipercepat oleh sinkronisasi.
- Ultra boss butuh party 5 dengan peran class masing-masing; script ini
  menyinkronkan progresnya, bukan menggantikan peran party.

Target akhir grup:
- Semua class ultra: Legion Revenant, ArchPaladin, LightCaster, Lord of
  Order, Void Highlord, Stone Crusher, Dragon of Time, Chaos Avenger.
- Item pendukung damage +30/+50/+51%, global maupun tagged: Burning Blade
  of Abezeth (+30%), armor tagged +50%, Exalted Apotheosis (+51%).
- Enhancement Awe (Mana/Health Vamp) dan Forge.
- LightCaster jalur LightMage butuh AC, bukan murni F2P.

Manajemen inventory otomatis (CmdAutoBank sebelum tiap fase):
- Item fase dicek dulu: sudah di bag dilewati, ada di bank dipindah ke bag,
  tidak ada di keduanya baru farming. Jadi tidak farming item yang sudah punya.
- Bag penuh (BagCapacity 60, sesuaikan dengan slot bag akunmu): item yang
  tidak dibutuhkan, tidak dipakai, dan bukan AC dipindah ke bank.
- Item keep-list, item terpakai, dan item AC tidak pernah dibank otomatis.

Prioritas bantuan grup:
- Fresh dulu, lalu mid, lalu endgame. Akun yang selesai fase duluan, setelah
  60 detik menunggu di barrier, join ke map/cell akun yang tertinggal untuk
  membantu, bukan menunggu diam. XP party tidak terbagi.
- Master/maid tidak berpengaruh ke progres grup.

Prioritas gratis vs bermodal AC/event:
- Selesaikan dulu semua target gratis F2P: Oracle, Blade of Awe, Scarlet
  Sorceress, Lord of Order, StoneCrusher, ArchPaladin, Burning Blade of
  Abezeth, Exalted Apotheosis, Chaos Avenger, Dragon of Time, Void Highlord.
- Bermodal AC/event, fase opsional, dilewati otomatis dan tidak memblokir
  grup: LightCaster (LightMage 1.000 AC), Legion Revenant (Undead Warrior
  Armor 1.200 AC, sellback 1.080 dalam 24 jam; pet efisien hanya saat event).
- Status menunggu modal/event tampil di log script fase 08 dan README ini;
  grup tetap lanjut target gratis berikutnya.

Delay anti-spam:
- Antar command default 700 ms + jitter acak 0-400 ms.
- Sebelum request quest/join default 1.500 ms + jitter, supaya 5 akun
  tidak mengirim request serentak persis bersamaan ke server AQW.
- Bisa diatur di menu Party GUI (Delay anti-spam). Akun yang sedang
  menunggu delay tampil di kolom status/error menu Party.
- Delay hanya berlaku untuk akun yang masuk grup party.

Quest medal shadowbattleon (ID terverifikasi packet pengguna 2026-12-18):
- 9421 Shadow Hunt Medal: turn-in 4.000 XP.
- 9422 Mega Shadow Hunt Medal: turn-in 8.000 XP.
- 9423 Early Autopsy: quest tambahan shadowbattleon, bukan prasyarat medal
  (medal terbukti tersedia/selesai saat Early Autopsy masih in progress).
- Akun <75 accept/complete/ambil ulang ketiganya tiap putaran farming;
  akun pembantu 75+ menunggu di barrier lalu help-join ikut kill.
- ID 9424-9426 belum dipakai karena belum terverifikasi packet.
