# Aturan lintas agent dan /skills di Kumo

## Tujuan

Bawa konfigurasi yang sudah dipakai owner di algo-dockers ke binary Kumo. Deploy di host lain langsung memakai file aturan dan skill yang tersedia untuk akun service, tanpa menambahkan entri memori atau template Telegram.

## Aktor dan alur

- Kumo membaca aturan global Markdown bersama dari second-brain atau file aturan global agent yang sudah terpasang.
- Seiring workspace berubah, Kumo memakai aturan repo aktif. Panduan terdekat dengan workspace berlaku dalam scope-nya.
- `/skills` mencantumkan skill universal. `/skills <nama>` meminta ringkasan kegunaan skill, dan `/skills <nama> <tugas>` menjalankan turn Kumo dengan panduan skill tersebut.

## Contoh konkret

| Situasi | Hasil |
| --- | --- |
| Workspace berada di repo dengan `AGENTS.md` | Turn mendapat panduan repo dan aturan global yang tersedia. |
| Repo memakai `CLAUDE.md` | Turn mendapat panduan repo tersebut. |
| `/skills fleet-ssh-access` dengan instalasi symlink universal | Kumo membaca `SKILL.md` yang sesuai dan menjelaskan kegunaannya. |
| `/skills` di host tanpa skill atau nama skill tidak ditemukan | Kumo memberi jawaban lokal yang menjelaskan kondisi tersebut. |

## Di luar scope

- Distribusi file privat dan pengaturan khusus runtime agent lain.
- Perubahan izin tool, penyimpanan sesi, serta rollout ke host yang sedang berjalan.

## Aturan

Lihat [invariants.md](invariants.md).
