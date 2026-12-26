<div align="center">

# Nusa Island

**15 panel Windows dalam satu garis kecil di tepi atas layar.**

[![Written in Rust](https://img.shields.io/badge/Written_in-Rust-E69568?logo=rust&logoColor=white)](src/main.rs)
[![Windows x64](https://img.shields.io/badge/Windows-x64-1675cf)](https://github.com/Muhafaizz/NusaDynamic/releases/tag/v0.3.0-beta.1)
[![Beta](https://img.shields.io/badge/versi-0.3.0_beta_1-594589)](https://github.com/Muhafaizz/NusaDynamic/releases/tag/v0.3.0-beta.1)
[![Uji Windows](https://github.com/Muhafaizz/NusaDynamic/actions/workflows/windows.yml/badge.svg)](https://github.com/Muhafaizz/NusaDynamic/actions/workflows/windows.yml)

**[Unduh installer](https://github.com/Muhafaizz/NusaDynamic/releases/download/v0.3.0-beta.1/Nusa-Setup-x64.exe)** · **[ZIP portable](https://github.com/Muhafaizz/NusaDynamic/releases/download/v0.3.0-beta.1/Nusa-Windows-x64.zip)** · [Website](https://nusa-island-windows.upbeat-ape-1788.chatgpt.site) · [Hasil uji](https://github.com/Muhafaizz/NusaDynamic/actions/runs/51906269833)

[![Rekaman uji Windows. Membuat tugas, mencentangnya, menulis catatan, memilih file dan mengubah tema.](docs/media/demo.webp)](https://github.com/Muhafaizz/NusaDynamic/raw/main/docs/media/nusa-windows.mp4)

[Putar video di website](https://nusa-island-windows.upbeat-ape-1788.chatgpt.site/#video) · [Unduh MP4 · 28 detik](https://github.com/Muhafaizz/NusaDynamic/raw/main/docs/media/nusa-windows.mp4)

</div>

**Nusa Island** adalah panel desktop Windows yang ditulis ulang seluruhnya dalam Rust. Arahkan kursor ke garis kecil di tengah tepi atas monitor utama. Pilih ikon untuk membuka panel, lalu geser kursor keluar atau tekan **Esc** untuk menciutkannya. Nusa tetap berjalan sampai kamu memilih **Pengaturan → Keluar**.

[Instalasi](#instalasi) · [Galeri](#galeri) · [18 pintasan AI](#18-pintasan-ai) · [Preferensi](#preferensi) · [Konversi](#konversi) · [Pengujian](#pengujian) · [Privasi](#privasi) · [Build dari sumber](#build-dari-sumber)

## Instalasi

Target utama Nusa adalah **Windows 11 x64**. Antarmuka egui dan integrasi Win32 ditulis dalam Rust. Pengguna tidak perlu memasang Rust, .NET, atau WebView. Jika Windows melaporkan `VCRUNTIME140.dll` hilang, pasang [Microsoft Visual C++ Redistributable x64](https://aka.ms/vs/17/release/vc_redist.x64.exe).

| Pilihan | Cara menjalankan | Cara menghapus |
| --- | --- | --- |
| Jendela Win32 | Pembuatan, tampilan kecil, tampilan terbuka dan penutupan lulus |
| Installer | Jalankan **Nusa-Setup-x64.exe** dan ikuti wizard. Instalasi berlaku untuk akun Windows saat ini. | Tutup Nusa lalu buka Pengaturan Windows → Aplikasi → Aplikasi terinstal. |
| Portable | Ekstrak **Nusa-Windows-x64.zip** sepenuhnya. Jalankan **Nusa.exe** dengan folder **assets** di sebelahnya. | Matikan **Mulai otomatis**, keluar dari Nusa, lalu hapus folder hasil ekstrak. |

> [!IMPORTANT]
> Versi beta ini belum ditandatangani secara digital. Unduh dari [rilis resmi](https://github.com/Muhafaizz/NusaDynamic/releases/tag/v0.3.0-beta.1). Cocokkan hasil `Get-FileHash .\Nusa-Setup-x64.exe -Algorithm SHA256` dengan [SHA256SUMS.txt](https://github.com/Muhafaizz/NusaDynamic/releases/download/v0.3.0-beta.1/SHA256SUMS.txt). Jika berbeda, jangan jalankan file tersebut. Tombol **Code → Download ZIP** hanya mengunduh kode sumber.

Jika kamu memakai versi C#, tutup aplikasi lama lebih dahulu. Cadangkan folder `%LOCALAPPDATA%\NusaIsland`. Saat pertama dijalankan, versi Rust mencoba membaca `state.json` dan menyimpan perubahan di `island.json`. Periksa kembali zona waktu dan preferensi startup. Simpan isi rak yang masih dibutuhkan. Catatan, tugas, dan preferensi tersimpan di luar folder instalasi.

## Galeri

Semua gambar berikut berasal dari aplikasi Nusa yang berjalan di Windows dalam mode pengujian. Klik gambar untuk memperbesar. Sebagian panel memakai data contoh, sedangkan layanan langsung dan sensor dinonaktifkan dalam rekaman.

| Kalender dan zona waktu | Tugas |
| --- | --- |
| ![Kalender dan tugas pada tanggal pilihan](docs/media/calendar.png) | ![Tugas selesai dengan waktu pembuatan](docs/media/tasks.png) |
| Pilih hari, ketik tugas, lalu tekan **+**. Klik zona di sisi kiri untuk mengganti waktu tampilan tanpa mengubah jam Windows. | Centang tugas yang selesai. Filter menurut hari ini, kemarin, tujuh hari terakhir, atau semua tanggal. |
| **Catatan** | **Rak file dan clipboard** |
| ![Catatan tersimpan lokal](docs/media/notes.png) | ![Tautan dan dokumen yang dipilih di rak](docs/media/shelf.png) |
| Tulis catatan dan kembali ke pekerjaanmu. Perubahan tersimpan otomatis di laptop. | Tempel teks, gambar, atau tautan. Seret file masuk, pilih beberapa item, lalu seret keluar untuk menyalin. |
| **Media** | **Timer** |
| ![Pemutar menunggu sesi media](docs/media/media.png) | ![Timer dijeda setelah dimulai](docs/media/timer.png) |
| Buka media di aplikasi lain. Kontrol putar, jeda, posisi, volume dan pengulangan mengikuti kemampuan pemutar. Pilih file LRC sendiri untuk lirik berjalan. | Pilih durasi 1–1440 menit. Timer tetap berjalan saat panel menciut dan bisa dijeda atau dilanjutkan. |
| **Pencarian** | **Wallpaper** |
| ![Pencarian dalam folder](docs/media/search.png) | ![Pilihan enam wallpaper](docs/media/wallpaper.png) |
| Pilih folder, ketik nama, lalu tekan Enter. Klik hasil untuk memilihnya di Explorer. Maksimal 60 hasil, tanpa folder tersembunyi, sistem, junction dan symlink. | Pilih anime, kuliner, kucing, kota, fiksi, atau alam. Klik **Terapkan** untuk mengubah latar Windows. Resolusi aset saat ini 677 × 377 piksel per gambar. |
| **Tangkapan layar** | **Konversi lokal** |
| ![Pilihan tangkapan dan rekam layar](docs/media/capture.png) | ![Pilih file atau seret untuk dikonversi](docs/media/convert.png) |
| Gambar dan rekam area memakai Snipping Tool. Perekaman area memerlukan Windows 11 yang mendukungnya. Game Bar dapat merekam aplikasi tertentu. | Pilih atau seret file. Nusa menawarkan format yang sesuai lalu meminta lokasi salinan hasil. |
| **Aktivitas sistem** | **Waktu layar** |
| ![Panel sensor dalam mode uji](docs/media/system.png) | ![Waktu layar pada profil uji kosong](docs/media/usage.png) |
| CPU, GPU tersibuk, RAM, disk, jaringan dan suhu dibaca melalui Windows. Suhu zona ACPI bisa berbeda dari suhu inti CPU atau tidak tersedia. | Estimasi per aplikasi aktif dimulai saat Nusa berjalan. Waktu berhenti dihitung setelah satu menit tanpa input. Video panjang bisa kurang terhitung. |
| **Cuaca** | **Pengaturan Windows** |
| ![Pencarian cuaca Makassar](docs/media/weather.png) | ![Pengaturan volume dan kecerahan](docs/media/settings.png) |
| Masukkan kota dan tekan **Cek cuaca** untuk suhu, kelembapan, kondisi langit dan angin. | Atur volume dan kecerahan jika driver mendukungnya. Wi-Fi, Bluetooth, jaringan, tampilan, suara dan daya membuka pengaturan Windows. |

## 18 pintasan AI

Pilih ikon asisten, lalu gunakan tombol **1**, **2** atau **3**. Setiap ikon membuka situs layanan di browser bawaan. Nusa tidak mengirimkan isi catatan atau clipboard ke layanan tersebut.

| 01–06 | 07–12 | 13–18 |
| --- | --- | --- |
| ![Halaman pertama pintasan AI](docs/media/ai-1.png) | ![Halaman kedua pintasan AI](docs/media/ai-2.png) | ![Halaman ketiga pintasan AI](docs/media/ai-3.png) |
| ChatGPT, Gemini, Claude, Meta AI, Perplexity, Grok | Microsoft Copilot, DeepSeek, Le Chat, Qwen, Kimi, Poe | NotebookLM, GitHub Copilot, Manus, MiniMax, v0, Z.ai |

Akun, ketersediaan wilayah dan batas penggunaan ditentukan oleh masing-masing penyedia. [Daftar URL dan ikon](src/model.rs)

## Preferensi

Buka **Pengaturan → Preferensi**. Keempat opsi di baris pertama nonaktif saat instalasi baru.

![Preferensi mode, startup, pembaruan dan tema](docs/media/options.png)

| Opsi | Perilaku |
| --- | --- |
| Eco | Sampel aplikasi setiap 10 detik dan sensor setiap 9 detik. Mode biasa memakai 5 dan 3 detik. |
| Gaming | Saat jendela aktif memenuhi monitor utama, garis dan panel disembunyikan. Nusa muncul kembali setelah keluar dari layar penuh. Berlaku juga untuk video dan browser layar penuh. |
| Mulai otomatis | Jalankan Nusa saat akun Windows ini masuk. Versi portable harus tetap berada di lokasi semula. |
| Cek versi otomatis | Periksa GitHub Releases tiap 24 jam, termasuk beta. Klik **Instal** untuk mengunduh installer. Nusa memeriksa sumber, ukuran dan SHA-256 sebelum membuka wizard. |
| Tema | Pilih Laguna, Senja, Angkasa, atau Lumut. Atur opasitas 72–100% dan ukuran 80–120%. |

| Senja | Angkasa | Lumut |
| --- | --- | --- |
| ![Tema Senja](docs/media/sunset.png) | ![Tema Angkasa](docs/media/sky.png) | ![Tema Lumut](docs/media/forest.png) |

## Konversi

| Masukan | Keluaran yang tersedia |
| --- | --- |
| PNG, JPG, JPEG, BMP, TIFF, TIF, GIF | PNG, JPG, BMP, PDF, SVG dengan PNG tertanam |
| TXT, CSV, TSV, MD, DOCX, XLSX | DOCX, XLSX, PDF teks, TXT, CSV, SVG teks |

Nusa mengambil teks paragraf utama Word atau nilai tersimpan di `sheet1.xml` Excel. Tata letak, formula dan objek kompleks tidak dipertahankan. Sel Excel diekspor sebagai teks. GIF dan TIFF memakai satu bingkai. PDF dan SVG hanya tersedia sebagai keluaran. Tidak tersedia OCR atau pelacakan vektor.

Batas gambar 40 MB atau 24 MP. Batas dokumen 8 MB, 10.000 baris, 256 kolom dan 400.000 byte teks beserta pemisah sel. PDF teks hanya menerima ASCII. Pilih DOCX atau SVG untuk teks Unicode. Gunakan nama baru saat menyimpan.

## Pengujian

[Run Windows x64](https://github.com/Muhafaizz/NusaDynamic/actions/runs/51906269833) · [Ringkasan dan checksum](docs/pengujian.md) · [Skenario interaksi Rust](src/qa.rs) · [Daftar uji perangkat fisik](UJI-WINDOWS.md)

| Pemeriksaan | Hasil |
| --- | --- |
| Logika kalender, data, berkas, pengaturan dan pembaruan | 10 dari 10 lulus |
| Render antarmuka, teks ke PDF dan gambar ke PDF | 15 panel dan dua jalur PDF lulus |
| [Interaksi panel](docs/media/interactions.txt) | Klik, input teks, penyimpanan, seleksi, timer, tema dan pemetaan 18 URL lulus |
| Jendela Win32 | Pembuatan, tampilan kecil, tampilan terbuka dan penutupan lulus |
| Installer | Instalasi per pengguna, kecocokan hash EXE, jumlah 19 aset, dan uninstall lulus |

Paket, gambar dan video memakai [kode Rust 35169f3](https://github.com/Muhafaizz/NusaDynamic/commit/35169f39bcf6fed3abf8fb5eb0fb022c256099d2). [GitHub Actions](https://github.com/Muhafaizz/NusaDynamic/actions/runs/51906269833) menjalankan program pada Windows x64. Mode uji mengirim input ke egui dan menyimpan hasil render dengan data contoh. Video merangkai 226 frame tersebut dengan keterangan dan latar tambahan. Waktu langkah dipadatkan untuk demonstrasi. Rekaman ini tidak mengukur kecepatan aplikasi atau menampilkan desktop pribadi.

| Waktu video | Yang bisa dilihat |
| --- | --- |
| 00:00–00:06 | Tugas dibuat dari kalender lalu dicentang selesai. |
| 00:06–00:13 | Catatan ditulis, kemudian tautan dan dokumen dipilih di rak. |
| 00:13–00:18 | Tiga halaman pintasan AI dan enam wallpaper ditampilkan. |
| 00:18–00:21 | Timer dimulai lalu dijeda. |
| 00:21–00:28 | Eco dan Gaming diaktifkan. Tema berubah dan tersimpan. |

Pengujian otomatis belum mengukur penghematan RAM atau CPU pada laptop fisik. Sensor, perpindahan game layar penuh, login ulang, pembaruan ke versi berikutnya, interaksi dengan pemutar musik, dan perekaman desktop perlu dicoba di perangkat nyata.

## Privasi

- Catatan, tugas, nama aplikasi beserta durasi, kota dan preferensi disimpan sebagai teks biasa di `%LOCALAPPDATA%\NusaIsland\island.json`. Jangan gunakan untuk menyimpan kata sandi.
- Rak membaca clipboard saat kamu menempelkannya. Daftar rak hilang saat keluar. Salinan gambar tempelan dan berkas teks dari pilihan campuran dapat tertinggal di subfolder `Rak`. Hapus secara manual jika sudah selesai. Seret teks memakai clipboard Windows. File asli tidak dihapus saat item dilepas dari rak.
- Cuaca menghubungi Open-Meteo saat diminta. Pemeriksaan pembaruan menghubungi GitHub bila diaktifkan atau saat **Cek pembaruan** ditekan. Konversi dilakukan di laptop.
- Uninstall mempertahankan data pengguna. Untuk menghapusnya, tutup Nusa dan cadangkan data yang diperlukan sebelum menghapus folder NusaIsland. Ganti wallpaper dahulu jika memakai gambar dari folder tersebut.

## Build dari sumber

Gunakan Rust stable dengan target `x86_64-pc-windows-msvc`, Visual Studio Build Tools C++ dan Windows SDK. Jalankan di PowerShell dari akar repositori.

~~~powershell
cargo test --release --locked
cargo build --release --locked
New-Item -ItemType Directory -Force artifacts/portable
Copy-Item target/release/Nusa.exe artifacts/portable/
Copy-Item -Recurse -Force assets artifacts/portable/
~~~

Untuk merekam pengujian di Windows, tutup Nusa lain. Jalankan perintah berikut dari root proyek. Keluaran ditulis ke direktori kerja yang dipilih.

~~~powershell
$qa = New-Item -ItemType Directory -Force artifacts/qa
$app = (Resolve-Path artifacts/portable/Nusa.exe).Path
Start-Process $app -ArgumentList '--smoke --record' -WorkingDirectory $qa.FullName -Wait
~~~

[Workflow Windows](.github/workflows/windows.yml) membangun paket portable dan [installer Inno Setup](installer/Nusa.iss), lalu menguji pemasangan dan penghapusan pada runner sementara.

## Kredit

[PixelPerch](https://github.com/Rover1218/PixelPerch) menjadi referensi tampilan dan susunan dokumentasi. Aplikasi dan rekaman di sini berasal dari Nusa Island. Ikon dari [Lobe Icons](https://github.com/lobehub/lobe-icons). Merek tetap milik pemilik masing-masing. Wallpaper dibuat dengan bantuan AI. Cuaca dari [Open-Meteo](https://open-meteo.com/) dengan [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [Lisensi ikon](Licenses/LICENCE-icons.txt) dan pemberitahuan dependensi Rust disertakan di folder Licenses dalam paket.
