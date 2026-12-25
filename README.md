# Nusa Island

Panel hover berbahasa Indonesia untuk Windows x64. Arahkan kursor ke garis di tengah tepi atas monitor utama. Pilih salah satu dari 15 ikon. Tekan Esc untuk menciutkan, atau buka **Pengaturan → Keluar Nusa** untuk menghentikan aplikasi.

**0.1 beta** · Target utama Windows 11 x64 · C# / WPF · Portable · Belum ditandatangani

[Petunjuk penggunaan](PANDUAN.txt) · [Pengujian Windows](UJI-WINDOWS.md) · [Status build](https://github.com/Muhafaizz/NusaDynamic/actions) · [Rilis](https://github.com/Muhafaizz/NusaDynamic/releases)

## Unduh beta dan lihat tampilan

[Galeri interaktif 15 panel](https://nusa-island-windows.upbeat-ape-1788.chatgpt.site) · [Build Windows yang diuji](https://github.com/Muhafaizz/NusaDynamic/actions/runs/51841445494)

Masuk ke GitHub, buka build di atas, lalu pilih **Nusa-Windows-x64-build** di bagian **Artifacts**. Ekstrak ZIP luar dan ZIP di dalamnya. Artefak ini bersifat sementara. Jika sudah kedaluwarsa, ikuti petunjuk build di bawah.

Build `9bc4e3e` lulus 35 uji logika, render 15 panel Windows dan dua pengujian pembuatan PDF. Uji ini belum memverifikasi perangkat fisik atau semua interaksi. SHA-256 Nusa.exe pada build tersebut adalah `84edef6b1724cd40cb522719ccfa7008dfba55ef28448341985091c06b16151a`.

## Menjalankan

Ekstrak ZIP portable secara utuh, pertahankan folder Assets di samping Nusa.exe, lalu jalankan sebagai pengguna biasa. Runtime disertakan. Windows 10 x64 build 19041 merupakan batas target kompilasi. Rekam area memerlukan Windows 11 dengan Snipping Tool yang mendukung perekaman. Dukungan Windows 10 dan performa laptop kelas bawah belum diverifikasi. ZIP dari tombol Code di GitHub berisi sumber yang perlu dikompilasi.

## Fitur dan batasan

| Panel | Cara kerja |
| --- | --- |
| Media | Membaca sesi media aktif Windows ketika panel dibuka. Ada sampul jika tersedia, play/pause, sebelumnya, berikutnya, ulang satu, slider posisi, waktu berjalan dan sisa, serta volume sistem. Kontrol bisa ditolak oleh pemutar. Impor LRC berpenanda waktu milik sendiri untuk lagu aktif. Ketepatan mengikuti timestamp dan timeline pemutar. |
| Pencarian | Pilih folder atau gunakan profil pengguna. Cari nama secara rekursif hingga 60 hasil. Folder tersembunyi, sistem, junction dan symlink dilewati. Klik hasil untuk memilihnya di Explorer atau seret keluar. |
| Asisten AI | Membuka ChatGPT, Gemini, Claude, Meta AI, Perplexity atau Grok di browser. Tidak meneruskan isi catatan. |
| Kalender | Minggu dimulai hari Minggu dengan nomor pekan ISO. Pilih zona Windows atau Makassar. Pilihan hanya mengubah tampilan kalender dan penanggalan tugas baru. Jam sistem dan tugas lama tetap. |
| Tugas dan catatan | Tambahkan tugas bertanggal dari kalender. Centang selesai, sortir hari ini, kemarin, tujuh hari atau semua. Tanggal tugas dan jam pembuatan tampil. Catatan bersama tersimpan otomatis di laptop. |
| Rak | Tempel clipboard secara manual atau seret masuk. Klik untuk pilih beberapa, seret keluar dalam mode salin. Teks dan file merupakan jenis data berbeda. Aplikasi tujuan bisa memilih hanya satu jenis. Rak memegang referensi ke file asli dan tidak memantau clipboard. |
| Wallpaper | Enam ilustrasi lokal, satu per kategori. Setiap potongan berukuran 677 × 377 piksel sehingga bisa terlihat lunak di layar besar. |
| Tangkapan | Memanggil Snipping Tool untuk gambar dan video area. Game Bar untuk aplikasi yang didukung. Pilihan area, izin, dan penyimpanan mengikuti alat Windows. |
| Konversi | Lihat matriks di bawah. Proses lokal. |
| Sistem | CPU, GPU berdasarkan mesin tersibuk, RAM, lalu lintas disk dan jaringan, serta suhu zona ACPI melalui WMI. Sensor bisa kosong, terhalang izin, atau berbeda dari suhu inti CPU. |
| Waktu layar | Estimasi penggunaan aplikasi aktif, hari ini atau tujuh tanggal lokal terakhir. Sampel setiap lima detik. Mengabaikan Nusa dan periode tanpa input setelah 60 detik, sehingga video panjang bisa kurang terhitung. Tidak membaca riwayat sebelum Nusa berjalan. |
| Cuaca dan timer | Nama kota dan koordinat dikirim ke Open-Meteo hanya saat diminta. Hasil terakhir di memori sampai diminta kembali. Timer 1–1440 menit dengan jeda, lanjut dan reset. Tutup aplikasi untuk mengakhiri timer. |
| Pengaturan | Volume sistem dan kecerahan jika monitor mendukung WMI. Wi-Fi, Bluetooth, mode pesawat, tampilan, suara dan daya membuka panel pengaturan Windows. |

## Konversi

| Masukan | Pilihan hasil |
| --- | --- |
| PNG, JPG, JPEG, BMP, TIFF, TIF, GIF | PNG, JPG, BMP, PDF, SVG dengan gambar PNG tertanam |
| TXT, CSV, TSV, MD, DOCX, XLSX | DOCX, XLSX, PDF teks, TXT, CSV, SVG teks |

Format yang sama disembunyikan. PDF dan SVG hanya keluaran. Dokumen diambil sebagai teks paragraf utama Word atau nilai tersimpan pada sheet1.xml Excel. Tidak mempertahankan tata letak, objek, gaya, formula atau jenis data Excel. CSV memakai koma, TSV memakai tab. Sel Excel diekspor sebagai teks. Kolom CSV yang tampak seperti rumus diberi awalan apostrof. Tidak ada OCR maupun pelacakan vektor. GIF dan TIFF memakai satu bingkai. Batas masukan gambar 40 MB atau 24 MP, dokumen 8 MB, 10.000 baris, 256 kolom dan sekitar 400.000 karakter.

## Privasi dan performa

Data di %LOCALAPPDATA%\NusaIsland mencakup state.json berisi kota, zona, teks catatan, tugas dan waktu penggunaan agregat per nama proses dalam teks biasa. Nama jendela dan ketikan tidak direkam. Gambar tempelan ditulis ke file paste-*.png yang dibersihkan saat keluar normal. Jika aplikasi berhenti mendadak, file ini bisa tertinggal. Wallpaper yang dipakai disimpan sebagai BMP. Untuk menghapus data, tutup aplikasi, cadangkan yang diperlukan dan hapus folder data. Salinan yang sudah ditempelkan ke clipboard Windows tunduk pada pengaturan riwayat clipboard sistem.

Panel menciut menjadi 90 × 11 unit tampilan. Ketika tertutup tanpa timer aktif, aplikasi bangun tiap lima detik. Pembacaan sensor dijadwalkan per tiga detik hanya selama panel Sistem dibuka. Tidak ada agen browser yang dibundel. Ukuran unduhan termasuk runtime dan tidak menggambarkan RAM saat berjalan. Lihat prosedur pengukuran di UJI-WINDOWS.md.

## Build dari sumber

Gunakan SDK .NET 10.0.405 atau patch yang kompatibel dalam feature band yang sama, lalu jalankan dari root proyek.

~~~powershell
dotnet run --project Tests -c Release
dotnet restore App --locked-mode
dotnet publish App -c Release --no-restore -o artifacts/portable
~~~

Jalankan artifacts/portable/Nusa.exe di Windows. Mode --smoke membuat 15 gambar panel dan menguji dua jalur PDF memakai data uji di direktori kerja. Hentikan salinan Nusa lain dahulu. Workflow Windows mengunggah artefak pengujian dan paket beta jika berhasil. Tidak menerbitkan rilis otomatis.

Halaman statis ada di docs/index.html. Setelah verifikasi manual, GitHub Pages dapat memakai direktori docs di main. Pada domain github.io halaman mencari aset bernama Nusa-Windows-x64.zip pada rilis stabil terbaru. Tidak menampilkan tombol unduh jika aset belum tersedia.

## Kredit

Antarmuka terinspirasi oleh [PixelPerch](https://github.com/Rover1218/PixelPerch). Implementasi Nusa dikembangkan secara terpisah. Installer dan kode PixelPerch tidak disertakan. Ikon merek dari [Lobe Icons](https://github.com/lobehub/lobe-icons), hak merek milik pemilik masing-masing. Ilustrasi wallpaper dibuat dengan bantuan AI. Data cuaca dari [Open-Meteo](https://open-meteo.com/) dengan [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Periksa syarat layanan sebelum pemakaian komersial. Pemberitahuan komponen .NET, WinRT, NAudio, PDFsharp dan ikon terdapat di Licenses.
