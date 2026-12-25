# Pengujian Nusa Island 0.2.0 beta 1

## Bukti uji lokal

- Build Release win-x64 dari Linux dengan SDK .NET 10.0.405 dan paket terkunci berhasil. File PE Windows GUI x64 sudah dihasilkan.
- 50 pemeriksaan logika lulus. Daftar lengkap ada di HASIL-UJI.txt. Pengujian mencakup pergantian hari, tahun kabisat, zona waktu, filter, retensi dan penyimpanan, LRC, timer, pencarian serta konversi.
- Pembaca python-docx dan openpyxl berhasil membaca hasil uji DOCX dan XLSX. Nilai 001 tetap berupa teks, demikian pula string yang diawali tanda sama dengan di XLSX.
- Permintaan geocoding dan cuaca Makassar mengembalikan data yang diperlukan. Halaman HTML diperiksa dengan Chromium pada lebar 390, 768 dan 1280 piksel.
- Mode --smoke --record menguji tugas, catatan, rak, pintasan AI, timer dan preferensi di profil sementara. Workflow juga memasang paket, mencocokkan hash EXE dan 19 aset, lalu menjalankan uninstaller. Periksa hasil tiap run di GitHub Actions.
- Hasil di atas tidak menguji klik, sensor, pemutaran, konsumsi memori ataupun integrasi desktop fisik. Lihat Actions untuk hasil uji otomatis Windows yang terpisah.

## Pengujian di Windows sebelum rilis

Gunakan salinan data contoh yang tidak sensitif. Catat versi Windows, CPU, GPU, RAM dan skala layar. Jangan tandai lulus tanpa menguji.

- [ ] Jalankan EXE dari hasil ekstrak sebagai pengguna biasa. Periksa satu instans, hover, Esc, Alt+Tab, keluar, klik jendela lain dan perubahan skala 100%, 125%, 150%.
- [ ] Tempel teks, tautan, gambar, folder dan beberapa file. Seret ke Explorer dan editor. Pastikan file sumber tetap ada. Cek sesi setelah keluar.
- [ ] Cari di folder yang dipilih. Verifikasi hasil dengan nama Unicode, buka lokasi dan batalkan lewat Esc.
- [ ] Tambahkan tugas lewat kalender. Centang dan periksa ketiga rentang. Tulis catatan, tutup lalu buka lagi. Ganti zona waktu tanpa mengubah jam Windows.
- [ ] Coba volume dan kecerahan layar internal, monitor eksternal serta halaman Wi-Fi dan Bluetooth. Pastikan fitur tanpa dukungan memberi tanda atau jalur alternatif.
- [ ] Buka satu pemutar yang mendukung media Windows. Uji pause, lanjut, berikut, sebelumnya, ulang, seek dan berkas LRC sendiri. Periksa juga saat tidak ada pemutar.
- [ ] Periksa input 60 detik, diam 90 detik, kunci layar dan kembali dari sleep. Bandingkan akumulasi waktu per proses dan tanggal.
- [ ] Buka Sistem dan bandingkan dengan Task Manager selama 1 menit. Suhu ACPI tidak harus tersedia. Pastikan polling berhenti saat pindah panel.
- [ ] Ambil screenshot, rekam area dan uji Game Bar pada aplikasi yang mendukung. Pastikan panel menciut terlebih dahulu.
- [ ] Konversikan dokumen, CSV Unicode dan gambar contoh ke format yang tersedia. Buka hasil, uji file rusak dan batas ukuran. Periksa file sumber tetap utuh.
- [ ] Coba keenam wallpaper dan pintasan AI. Uji kota valid dan tak dikenal, koneksi terputus, timer selesai dan jeda.
- [ ] Catat rata-rata CPU, memori aktif serta puncak dari Task Manager selama 5 menit diam, 5 menit panel Sistem dan 5 menit setelah 30 siklus buka-tutup. Ulang pada laptop kelas rendah dan menengah.
- [ ] Tinjau privasi, pindai hasil build, periksa dependensi, tanda tangani paket dengan identitas penerbit jika tersedia, dan cek ulang hash sebelum membuat rilis.

- [ ] Aktifkan lalu matikan saat masuk, uji login ulang dan cek penghapusan entri setelah uninstall.
- [ ] Bandingkan Eco aktif dan nonaktif. Uji Gaming dengan F11 di monitor utama dan sekunder, lalu pastikan garis kembali.
- [ ] Buka lagi setiap tema, opasitas dan skala. Uji pembaruan saat tersedia versi baru dari repositori resmi.
