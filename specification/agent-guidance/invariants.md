# Invariants aturan lintas agent

| ID | Aturan | Verifikasi |
| --- | --- | --- |
| GUIDANCE-001 | Aturan global dan repo ditemukan dari file Markdown lokal. Scope repo berjalan dari akar Git ke workspace aktif dan aturan paling dekat diberikan terakhir. | Uji penemuan aturan dan prompt melalui fake provider. |
| GUIDANCE-002 | `/skills` memakai `~/.agents/skills`, termasuk direktori skill yang ditautkan oleh installer. Nama skill tidak dapat memilih file di luar direktori skill. | Uji daftar, nama yang hilang atau invalid, dan symlink. |
| GUIDANCE-003 | Metadata aturan dan isi skill masuk ke konteks turn dan diperhitungkan oleh compaction. Sesi menyimpan pesan owner dan tool trail seperti biasa, tanpa menyimpan salinan file aturan. | Uji fake provider dan pemeriksaan hasil turn. |
| GUIDANCE-004 | Tool yang dipanggil setelah pemuatan aturan atau skill tetap memakai mode approval dan batas workspace biasa. | Regresi approval dan tool baca. |
