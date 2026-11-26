# WSM Target Contract / Цільовий контракт WSM

`wsm-target-contract` є нейтральним, машинно-читаним контрактом ABI для
першої x86_64-цілі WSM. Його читають два рівноправні споживачі:

```text
CML — емітує код, який зобов'язаний дотримуватися контракту
wsm-os-lisp — надає рантайм і платформове виконання цього контракту
```

Репозиторій навмисно не є ні компілятором, ні рантаймом. Він визначає лише
спільну межу: слово й теги значень, вирівнювання `cons` і closure-дескриптора,
ABI виклику x86_64 та імена дозволених runtime imports. Це розриває колишню
циклічну залежність `CML → wsm-os-lisp → CML`.

The repository is deliberately neither a compiler nor a runtime. It defines
only their shared target boundary: value words/tags, `cons` and closure
alignment, the x86_64 calling ABI, and allowed runtime imports.

## Структура / Structure

- `wsm-os-target/` — Rust `no_std` package `wsm-os-target`; числове джерело
  істини і перевірки його меж.
- `target-contract.lisp` — згенерована Lisp-readable WSM-проєкція тих самих чисел. Її не
  редагують вручну; тест пакета вимагає байт-точної відповідності.

## Межі авторитету / Authority boundaries

SENS визначає мовну семантику; чинним джерелом є [Contract 12.0](https://github.com/juv4uk/sens/blob/main/contracts/language-contract-12.lisp). CML визначає parsing, admission, IR та емісію; `wsm-os-lisp` визначає runtime, boot і платформову поведінку. Цей package фіксує лише спільне машинне представлення та ABI й не створює семантичних ідентичностей.

## Поточний стан Contract 12.0 — 2026-11-26

Поточний ABI v9 ще містить історичний `BoxedSid8`, `sid8` у generated projection та runtime imports `wsm_sid8_new` / `wsm_sid8_bits`. Ці активні value/identity-механізми не є відповідними Contract 12.0. Сам по собі фізичний байт може залишатися transport, але не семантичною ідентичністю.

CML закріплює ABI v9; `wsm-os-lisp` наразі закріплює ABI v8. Не оновлювати ці pins окремо від міграції API, Rust source, generated projection, runtime та незалежних SENS/QEMU свідків. Поки міграція не завершена, ABI v9 не слід описувати як Contract 12.0-conformant.

## Перевірка / Verification

```bash
cargo test -p wsm-os-target
```

Ліцензія авторської роботи — [ВОЛЬНІСТЬ](LICENSE).
