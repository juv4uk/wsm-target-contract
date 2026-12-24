; SPDX-License-Identifier: LicenseRef-VOLNOSTI
; Ратифікація профілю WASI: ЛИШЕ рівень witness. Решта профілю -- пропозиція.
; Автор рішення: AHAPXICT (власник), 24.12.2026.
(wasi-ratification
  (profile . v0)
  (date . "2026-12-24")
  (decided-by . "AHAPXICT")
  (owner-words . "дій згіно своїх рекомендацій")
  (recommendation . "ратифікувати зараз лише рівень witness")
  (issue . "juv4uk/wsm-target-contract#39")
  (ratified-tiers witness)
  (not-ratified-tiers collector)
  (import-module . wasi_snapshot_preview1)
  (witness-allowed-imports fd_read fd_write proc_exit))
