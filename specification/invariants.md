# Invariants untuk percakapan Kumo

| ID | Aturan | Verifikasi |
| --- | --- | --- |
| CHAT-001 | Model mendapat workspace aktif yang benar, termasuk override chat, dan instruksi memilih tool baca lokal untuk file di workspace. | Fake provider merekam prompt untuk chat default dan chat dengan override. |
| CHAT-002 | Instruksi model meminta bahasa sesuai owner, kelanjutan dari persetujuan percakapan yang jelas, dan penjelasan kegagalan berdasarkan hasil tool. | Fake provider memeriksa instruksi. Contoh percakapan diuji ulang saat penerimaan. |
| CHAT-003 | Mode YOLO melewati approval per panggilan pada chat dan tugas terjadwal, mencatat keputusan `yolo` untuk aksi yang biasanya memerlukan approval, dan bekerja dengan izin akun service. Mode standar tetap memakai approval Telegram dan menolak bila izin ditolak atau kedaluwarsa. | Uji pilihan CLI dan alur tool dengan fake provider serta Telegram lokal. |
| CHAT-004 | Turn tanpa operasi yang mencapai lima detik memakai indikator mengetik. Turn dengan operasi lambat menampilkan maksimal satu pesan status sementara selama pekerjaan aktif dan menghapusnya setelah hasil terkirim. | Uji dengan waktu virtual untuk operasi cepat, operasi lambat berulang, menunggu approval, dan penyelesaian yang sukses atau gagal. |
| CHAT-005 | Pembacaan dan daftar direktori tetap dibatasi oleh workspace yang dikonfigurasi, termasuk saat jalur melewati symlink. | Jalankan regresi jalur tool baca. |
