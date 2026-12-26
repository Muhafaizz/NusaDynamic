# Bukti pengujian Nusa Island 0.3.0-beta.1

[Windows x64 • run 51906269833](https://github.com/Muhafaizz/NusaDynamic/actions/runs/51906269833) memakai [35169f3](https://github.com/Muhafaizz/NusaDynamic/commit/35169f39bcf6fed3abf8fb5eb0fb022c256099d2). Hasil berikut berlaku untuk paket yang dibangun pada run ini.

- Sepuluh uji logika lulus. Cakupannya meliputi pergantian tanggal, filter, aktivitas, layar penuh, timer, LRC, metadata rilis, konversi, ekspor CSV dan pembacaan data lama.
- Jendela Win32 berhasil dibuat, ditampilkan dalam dua ukuran, lalu ditutup.
- Seluruh 15 panel dirender. [Skenario pengujian](../src/qa.rs) mengirim klik dan teks ke egui. [Keluaran program](media/interactions.txt) mencatat hasil. Video menyajikan 226 frame selama 28,25 detik pada 8 fps.
- Dua PDF dari masukan teks dan gambar berhasil dibuat. Pemeriksaan lanjutan membaca masing-masing satu halaman dan mengekstrak teks uji.
- Inno Setup memasang aplikasi untuk pengguna saat ini. Hash Nusa.exe sama dengan versi portable dan semua 19 berkas PNG tersedia. Penghapusan instalasi berhasil.
- Pemeriksaan ulang ZIP portable tidak menemukan kerusakan. Kedua paket cocok dengan checksum yang dihasilkan saat build.

## SHA-256

~~~
a6e2617580560fde2e7f3faf11955534dfcf1c0594106c516334242e52eb6ca3  Nusa-Windows-x64.zip
9bafd5a1443ff18830184a19951a7602a974642d8644f4388fb5533175d48ccd  Nusa-Setup-x64.exe
~~~

## Batas pengujian

Belum ada pengukuran RAM atau baterai di laptop fisik. Pengujian tidak masuk ke layanan AI, mengoperasikan sensor laptop, merekam layar pribadi, atau mengubah pengaturan perangkat nyata. Untuk uji lanjutan, lihat [daftar uji Windows](../UJI-WINDOWS.md).
