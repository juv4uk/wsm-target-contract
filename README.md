<!-- vyshnia-logo -->
<h5 align="center"><samp>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;,-.&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;,'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.--'.-'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;.&nbsp;&nbsp;\&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;|&nbsp;&nbsp;'&nbsp;.&nbsp;&nbsp;|&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;\&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;`---'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;.-~~~~~~~~~~~~~~~~~~~~~-.<br>
&nbsp;(&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;)<br>
&nbsp;`-.__.-~~-.__.-~~-.__.--'<br>
&nbsp;|&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;|<br>
&nbsp;|=======================|<br>
&nbsp;|&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;|<br>
&nbsp;|_______________________|
</samp></h5>

# WSM Target Contract / Цільовий контракт WSM

**Автор · Author:** [AHAPXICT](https://github.com/juv4uk)

> **Виправлення атрибуції · Attribution correction:** Машина або програмний інструмент не визнаються автором чи співавтором; докладна декларація й аудит історичних записів — [AUTHORSHIP-CORRECTION.md](AUTHORSHIP-CORRECTION.md).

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
- `wasi-profile.lisp` / `wasi-profile.json` — згенеровані проєкції **пропозиції**
  мінімального спільного WASI-профілю (`wsm-os-target/src/wasi.rs`), плюс
  `docs/wasi-minimal-profile.md`. Профіль має два рівні можливостей: `witness`
  (stdio + вихід, детермінізм за побудовою) і `collector` (`witness` плюс
  читання одного дерева, яке хост відкрив наперед; детермінізм несе хеш цього
  дерева, який хост зобов'язаний записати у свідчення). Це не контракт і не
  ратифіковане рішення: статус `proposal-awaiting-owner-ratification` несе і
  текст, і обидві проєкції.

## Межі авторитету / Authority boundaries

SENS визначає мовну семантику; чинним джерелом є [Contract 12.0](https://github.com/juv4uk/sens/blob/main/contracts/language-contract-12.lisp). CML визначає parsing, admission, IR та емісію; `wsm-os-lisp` визначає runtime, boot і платформову поведінку. Цей package фіксує лише спільне машинне представлення та ABI й не створює семантичних ідентичностей.

## Поточний стан Contract 12.0 — 2026-11-27

**`runtime-proven` (локальний `cargo test --workspace`):** нейтральний ABI кандидат
має version 11. Історичні активні маршрути `sid8`, `BoxedSid8`,
`wsm_sid8_new`/`wsm_sid8_bits` вилучено з Rust source, runtime imports і
generated projection; дискримінант 4 лишається пенсіонованим, а не
перепризначеним. `target-scope` тепер називає SENS Contract 12.0 як семантичну
владу замість застарілого `external-my-lisp-contract`. Проєкція
`target-contract.lisp` згенерована з Rust через
`cargo run -p wsm-os-target --example emit_projection`, а тест
`committed_wsm_projection_is_current` перевіряє байт-точну відповідність.

**Не оновлено:** `CML pin у `wsm-os-lisp` досі веде на компілятор із активним SID8 fallback. `wsm-os-lisp` уже закріпив ABI v11: `b2176f95e1965d6c3c425dd42bde95958d5d4469`. ABI v11 більше не експортує `wsm_atom` / `wsm_eq`: активний D1 шлях — лише `wsm_atom_predicate_bit` / `wsm_eq_predicate_bit`. Історична `operation-table.lisp` переведена в `archive-only` і не надає callability. Обидва споживачі ще мають пройти власну повну Contract 12.0 міграцію.

**Не доведено / UNPROVEN:** повна відповідність Contract 12.0 на всіх споживачах, SENS oracle parity, release GO. Цей ABI pin є Contract-12-сумісною межею імпортів, але компілятор CML і runtime endpoint-и споживачів мають пройти власні позитивні/негативні свідки. Цей коміт не оголошує міграцію всієї екосистеми завершеною.

## Перевірка / Verification

```bash
cargo test --workspace
cargo run -p wsm-os-target --example emit_projection > /tmp/target-contract.lisp
cmp /tmp/target-contract.lisp target-contract.lisp
```

Права та ВОЛЬНОСТІ для авторської роботи — [LICENSE](LICENSE).


## Права та ВОЛЬНОСТІ

Канонічний текст у [LICENSE](LICENSE) — п'ять положень ВОЛЬНОСТЕЙ. Він виражає свободу користування, вивчення, зміни й творення нового, пам'ятання про волю іншого, недопущення панування над наступниками та прагнення залишати більше можливостей і менше залежності.

**Наша оригінальна робота — під ВОЛЬНОСТЯМИ; чужа — під її власною ліцензією.** Upstream, форки, дзеркала, імпортовані дерева, бібліотеки, залежності, сторонні тексти, дані, моделі, медіа та інші запозичення зберігають свої LICENSE, COPYING, NOTICE, SPDX, copyright й атрибуцію. Сам факт розміщення в нашому репозиторії не змінює походження.

Переваги ВОЛЬНОСТЕЙ — коротка людяна форма, простота ознайомлення, свобода досліджувати й творити, взаємність волі, рівність автора й отримувача перед принципом, свобода наступників і орієнтир на меншу залежність. Усе сказано в самому LICENSE; не приписуйте йому положень, яких у ньому немає.

Повна політика для агентів і provenance-межі: [LICENSING-POLICY.md](https://github.com/juv4uk/pravda/blob/master/docs/LICENSING-POLICY.md).


## Ліцензія та походження

**Авторство.** Авторська робота в цьому репозиторії є виключно роботою AHAPXICT. Автор не дозволяє применшувати його внесок у розвиток наук і технологій або приписувати його роботу машині чи іншій людині.

**Authorship.** The authored work in this repository is solely the work of AHAPXICT. The author does not permit belittling this contribution to science and technology, or attributing the work to a machine or to another person.

Авторська робота AHAPXICT у цьому репозиторії — під **ВОЛЬНОСТЯМИ** ([LICENSE](LICENSE)). Чужі роботи, upstream, форки, vendor, submodule, SDK, залежності, дані, моделі, firmware та медіа зберігають власні ліцензії, права, attribution і NOTICE. Кореневий LICENSE не перелицензовує автоматично все дерево.

Переваги ВОЛЬНОСТЕЙ: свобода користування, вивчення, зміни й творення нового; взаємність волі; симетрія автора й користувача; недопущення влади над наступником; орієнтир на більше можливостей і меншу залежність; лаконічність і людська зрозумілість. Усе сказано в самому LICENSE.

Не називай ВОЛЬНОСТІ MIT/GPL/Apache, copyleft, public domain, OSI-approved або стандартним SPDX ID. Не домислюй патентні права, warranties, liability, termination, sublicensing, source disclosure, share-alike чи галузеві заборони. Не переносити VEPL/HFL-чернетки в чинні умови. Не змінюй LICENSE без прямого рішення власника.



Повні правила для агентів, переваг і provenance: [політика ВОЛЬНОСТЕЙ](https://github.com/juv4uk/pravda/blob/master/docs/LICENSING-POLICY.md).

Історичні машинні записи авторства та співавторства в Git зафіксовані в [реєстрі корекцій атрибуції](https://github.com/juv4uk/pravda/blob/master/docs/AUTHORSHIP-CORRECTIONS-2026-12-23.md); ці записи не визнаються людським авторством.
