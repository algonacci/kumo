# Kumo lebih natural di Telegram

## Tujuan

Kumo mengikuti cara owner ngobrol dan menuntaskan langkah yang bisa dikerjakan dari konteks yang sudah ada. Saat owner menyebut catatan di mesin Kumo, Kumo mulai dari file lokal dan melaporkan hasil yang benar-benar didapat. Chat memberi cukup umpan balik saat pekerjaan lama dan tetap ringkas untuk langkah cepat.

## Aktor dan alur

1. Owner menyampaikan tujuan lewat Telegram, termasuk dengan bahasa sehari-hari atau jawaban singkat seperti “gas” saat menanggapi rencana yang baru ditawarkan Kumo.
2. Kumo memakai workspace aktif chat sebagai konteks untuk memilih tool. Untuk permintaan membaca atau mendaftar file lokal, Kumo mencoba tool baca bawaan terlebih dahulu. Jika hasilnya gagal, Kumo mengikuti error yang benar-benar dikembalikan dan mencari jalur lokal yang sesuai.
3. `kumo run --yolo` menjalankan tool langsung, termasuk shell, delegasi Kamui, dan MCP, untuk chat owner dan tugas terjadwal. Tanpa flag, gateway memakai tombol persetujuan yang sudah ada. Pertanyaan biasa dipakai saat ada informasi penting yang belum bisa ditemukan dari konteks atau tool baca.
4. Selama bekerja, Kumo memakai indikator mengetik. Operasi yang mencapai lima detik boleh memunculkan satu pesan status sementara untuk turn tersebut. Kumo menghapusnya ketika meminta jawaban owner atau selesai mengirim hasil.
5. Kumo menjawab dengan bahasa yang dipakai owner. Untuk permintaan operasional, jawaban menonjolkan hasil yang sudah diverifikasi dan hambatan yang masih perlu keputusan owner.

## Contoh konkret

| Input dan situasi | Hasil yang diharapkan |
| --- | --- |
| “Baca dari second brain Infra”, dengan workspace `/home/algo` | Kumo mulai dari daftar direktori `second-brain/Infra` atau membaca `second-brain/Infra/README.md` dengan tool lokal. |
| Tool mengembalikan `path does not exist` untuk sebuah catatan | Kumo mengecek direktori induk dan menjelaskan kegagalan sesuai hasil tool. |
| “Gas” setelah Kumo mengusulkan satu langkah berikutnya | Kumo melanjutkan langkah yang jelas. Dalam mode YOLO, tool langsung dijalankan. Dalam mode standar, gateway menampilkan tombol untuk tool yang memerlukan persetujuan. |
| Beberapa tool selesai dalam kurang dari lima detik per operasi | Owner melihat indikator mengetik saat Kumo bekerja dan menerima satu jawaban hasil. |
| Satu pemeriksaan berlangsung lebih dari lima detik | Owner mendapat satu pesan status sementara. Jika berlangsung pemeriksaan lain dalam turn yang sama, jumlah pesan status tetap satu. |

## Aturan

Lihat [invariants.md](invariants.md) untuk aturan yang harus terbukti lewat pengujian.

## Di luar scope

- Akun Linux, izin file, akses SSH, dan batas direktori yang ditegakkan tool.
- Protokol tombol persetujuan Telegram, format penyimpanan izin, dan notifikasi hasil job latar.
- Menjalankan build atau deploy aplikasi yang muncul di contoh chat.

## Rollout

Di `algo-dockers`, upgrade binary setelah backup SQLite dan jalankan service sebagai `algo` dengan `--yolo`. Gunakan `/home/algo` sebagai workspace default. Workspace per chat tetap bisa dipilih dengan `/workspace`.
