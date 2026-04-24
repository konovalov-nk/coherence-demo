Вот такая проблема сразу возникла

# ID

PRODUCT-1

# Feature Name

Scaffold / Initialize stacked-commits repository

# Specification Level

Product

# Scenarios

Users are Developers who want to start `stc` workflow in an existing Git
repository with safe defaults.

## Initialize repository from defaults

1. Developer runs `stc init`.
2. CLI asks minimal setup questions (for example `commentChar`, base branch).
3. Tool creates local `stc` config and required default files.
4. Tool updates Git/local files only when needed (for example `core.commentChar`,
   `.gitignore` entries).
5. Tool prints summary and next steps.

# Owner

@konovalov-nk

# Documentation links

- https://git-scm.com/docs/git-config
- https://git-scm.com/docs/gitignore

# Status

draft

# Acceptance Criteria

- Running initialization in a Git repository creates required `stc` files.
- Existing repo files are preserved; changes are additive and non-destructive.
- Invalid environment/input returns actionable error messages.
- Command can be re-run safely without breaking existing setup.

и я думаю в чём тут разница между scenario / AC

по-идее AC это e2e спека, но в e2e спеках мы наверное тоже дизайним под сценарий - пользователь - кейс

т.е. они как бы получается дублируют друг друга, а хотелось бы избежать этого

AC линкуется к файлам конкретным

Scenario? хм, не знаю

---------------------------------------------

Да, ты правильно почувствовал проблему: **если писать scenarios и AC в одном стиле, они начинают дублировать друг друга**.

Я бы развёл их так:

* **Scenario** = человеческий narrative/use case
  “что за человек, в каком контексте, чего хочет добиться, какой happy path / edge path”
* **Acceptance Criteria** = **проверяемые утверждения**
  “что должно быть истинно, чтобы считать фичу принятой”

То есть:

* **Scenario** отвечает на:
  **зачем / для кого / в каком потоке используется**
* **AC** отвечает на:
  **что именно можно проверить руками, тестом, e2e, линтером, агентом**

---

## Простое правило

Если пункт звучит как:

> Developer runs `stc init` and gets guided through repo setup

это **scenario**.

Если пункт звучит как:

> Running `stc init` in a Git repository creates `.stc/...` files without deleting existing repo files

это **AC**.

---

## Почему оба полезны

### Scenario

нужен, чтобы:

* быстро понять продуктовый смысл
* не потерять user intent
* не превратить спеку в список тестов без души

### AC

нужен, чтобы:

* можно было валидировать implementation
* линковать к e2e/spec/tests/code
* ставить gate “done / not done”

---

## Как избежать дубляжа

Не писать scenarios как пошаговый test case.

Вот это у тебя сейчас:

```md
1. Developer runs `stc init`.
2. CLI asks minimal setup questions...
3. Tool creates local `stc` config...
```

Это уже **почти тестовый сценарий**, поэтому он лезет на территорию AC/e2e.

Я бы scenarios делал **короче и более продуктово**, а AC — более конкретными.

---

## Я бы переделал так

### Scenarios

```md
# Scenarios

## Initialize repository for `stc`
Developer wants to enable `stc` in an existing Git repository and get safe defaults
without manually editing Git or repo configuration.

## Re-run initialization safely
Developer runs initialization again in an already prepared repository and expects
idempotent, non-destructive behavior.

## Fail with actionable guidance
Developer runs initialization in an unsupported or invalid environment and expects
clear, actionable error messages.
```

### Acceptance Criteria

```md
# Acceptance Criteria

- Running `stc init` inside a Git repository creates required local `stc` files.
- Initialization does not delete or overwrite unrelated existing repo files.
- Git/local config changes are additive and only applied when needed.
- Re-running `stc init` is safe and does not corrupt existing setup.
- Running in an invalid environment returns actionable error output.
- On success, CLI prints a summary of applied changes and suggested next step.
```

Вот так уже чисто:

* **Scenarios** = use cases
* **AC** = observable outcomes

---

## E2E тогда где?

Вот тут важный момент:

**AC ≠ e2e spec**
AC — это **источник требований для e2e**, но не сам e2e.

Связь такая:

* **Scenario** → зачем существует фича
* **AC** → что должно быть true
* **E2E spec/test** → как именно мы это проверяем в реальном потоке

То есть e2e может покрывать несколько AC сразу.

Например:

* E2E: `init_in_existing_git_repo_with_defaults`

  * покрывает AC1, AC2, AC3, AC6

---

## Про линковку к файлам

Тут я бы делал так:

* **AC** можно и нужно линковать к:

  * e2e tests
  * code paths
  * docs
  * commands
* **Scenario** обычно не надо линковать к коду напрямую

Scenario — это больше **человеческий вход в смысл фичи**.
AC — уже **мост к implementation и validation**.

---

## Мой совет для твоей системы

Если хочешь минимизировать шум, структура может быть такой:

```md
# ID
# Feature Name
# Specification Level
# Owner
# Status
# Documentation links

# Summary

# Scenarios

# Acceptance Criteria

# Notes
```

И ещё жёсткое правило:

* **Scenarios** — максимум 2–4 штуки
* **AC** — только проверяемые statements
* не писать в scenarios numbered test flow, если не хочешь дублей

---

## Ещё более радикальный вариант

Если фича маленькая, можно вообще убрать `Scenarios` и заменить на:

* **User Intent**
* **Acceptance Criteria**

Например:

```md
# User Intent
Developer wants to enable `stc` in an existing repository with safe defaults.

# Acceptance Criteria
...
```

Для маленьких CLI-фич это часто даже лучше.

---

Мой честный take:
у тебя **AC намного важнее**, потому что именно они потом смогут цепляться к e2e, коду и freshness gate.
`Scenario` нужен только как короткий human-readable контекст, а не как параллельная спецификация того же самого.

-----------------------------------------------------------

Я ещё думаю

- Problem / Goal / Intent -> что конкретно мы хотим решить, какую проблему
- Scenario = User + Flow, проблема под разными углами (юзкейсами), как конкретно решается проблема с точки зрения пользователя(-ей)
- Non-goals (+why) -> отдельно опционально что мы явно не хотим решать и почему
- AC -> что должно выполняться, чтоб фича работала как надо (тут уже каждый statement мы мапим конкретно на e2e тест, и ок если несколько стейтментов покрывается одним тестом)


И ещё такой супер важный момент.
Вот у нас есть проблема, есть кейсы, юзеры, AC, non-goals. Но конкретно в этой спеке я не понимаю как её "визуализировать". 

Визуализацию я понимаю так:

- это либо сценарий, либо AC, где я имею представление, кто такой пользователь, и какой у нас контекст (developer // CLI утилита которая работает с файлами и git)

И я хочу увидеть:
- state/модели которые у нас есть (файлы, строки в базе, поле "email" на фронте, т.е. модель данных если она есть) -- тут конкретно речь про `.stc-config` + `git config core.commentChar` + `.gitignore`. Значит я хочу "увидеть" эти файлы, чтобы у меня в мозгу было "ага, вот три вещи с которыми мы работаем, от которых фича зависит: 2 файла и вывод команды git"
- Состояние файлов ДО и ПОСЛЕ:

К примеру сценарий "## Initialize repository for `stc`".
У нас нет файлов никаких, гит установлен к примеру, .gitignore присутствует

До:
.stc-config -> None (файл не создан)
.gitignore -> допустим есть, но пустой
git config core.commentChar -> пусто (т.е. default)

После:
.stc-config -> содержимое файла
.gitignore -> содержимое файла
git config core.commentChar -> ';' (поменяли на ";")

Идея новая или нет? Как это визуализировать правильно и чья это responsibility? Человека который спеку пишет? Внутри AC делаем фичу которая показывает шо происходит?


Потому что сценарий "Developer wants to enable `stc` in an existing Git repository and get safe defaults without manually editing Git or repo configuration." этого не показывает == в голове пусто: "а что же реально должно произойти, какие defaults? что такое git / repo configuration?"?

А в AC у нас: "- Running `stc init` inside a Git repository creates required local `stc` files." -> что за файлы, что я должен "загрузить" в мозг чтоб понять о чём речь?

---------------------------------------------

Да, это хорошая мысль. И нет, она не новая в смысле “никто до этого не думал”, но **для твоей системы это очень правильное направление**.

То, что ты описываешь, я бы сформулировал так:

* **проблема / intent** отвечает на “зачем”
* **scenario** отвечает на “кто и как этим пользуется”
* **AC** отвечает на “что должно быть true”
* а то, чего тебе не хватает — это **concrete state visualization**:

  * с какими артефактами работает фича
  * какое состояние у них до
  * какое после
  * что именно изменилось

И вот этот кусок реально критичен, потому что без него мозг не за что зацепиться. Получается спек вроде есть, но в голове туман.

## Где именно дыра

Вот это:

> Developer wants to enable `stc` in an existing Git repository and get safe defaults...

даёт intent, но не даёт картинки.

И вот это:

> Running `stc init` inside a Git repository creates required local `stc` files.

тоже слабовато, потому что “required files” — это абстракция, а не знание.

Человек читает и думает:

* какие файлы?
* где они лежат?
* что внутри?
* что считается default?
* что меняется в git config?
* что трогаем, а что нет?

То есть да — **нужен отдельный слой, который делает спеку “видимой”**.

---

## Я бы это не пихал в AC

Потому что тогда AC раздуется и станет смесью:

* требований
* примеров
* снапшотов
* тестовых фикстур

Это неудобно.

AC должны остаться короткими, проверяемыми statements.

Визуализацию я бы вынес в отдельную секцию.

## Как бы я это назвал

Лучшие варианты, по-моему:

* **Artifacts in Scope**
* **State Model**
* **Before / After Example**
* **Scenario Snapshot**
* **Concrete Example**
* **Worked Example**

Мой фаворит для твоего случая:

* **Artifacts in Scope**
* **Scenario Examples**

Потому что это сразу отвечает на два вопроса:

* “с чем вообще работает фича?”
* “что именно происходит на конкретном примере?”

---

## Кто за это отвечает

На моей модели — **человек, который пишет spec**.

Не тест.
Не код.
Не агент “как-нибудь выведет сам”.

Если фича работает с конкретными штуками — файлами, git config, DB rows, API payload, UI fields — **спека должна это назвать явно**.

Иначе у тебя получается pseudo-understanding:
ты читаешь слова, но не можешь собрать у себя в голове состояние системы.

Так что да, responsibility — у автора спеки.

Но не обязательно расписывать вообще всё. Достаточно:

* назвать артефакты
* показать 1–2 canonical before/after examples
* иногда добавить notes про defaults

---

## Что я бы добавил в шаблон спеки

Примерно так:

```md
# ID
# Feature Name
# Specification Level
# Owner
# Status
# Documentation links

# Problem / Goal / Intent

# Scenarios

# Artifacts in Scope

# Scenario Examples

# Non-goals

# Acceptance Criteria
```

---

## Как это выглядит на твоём `stc init`

### Artifacts in Scope

```md
# Artifacts in Scope

This feature may read or update the following local repository artifacts:

- `.stc-config`
  - local `stc` configuration file
- `.gitignore`
  - repository ignore rules
- `git config --local core.commentChar`
  - local Git comment character for this repository

The feature does not modify remote repository settings or global Git config.
```

Вот уже сразу лучше. Теперь мозг знает: ага, **3 артефакта**.

---

### Scenario Example

````md
# Scenario Examples

## Example: initialize repository with safe defaults

Context:
- current directory is an existing Git repository
- `.gitignore` exists and is empty
- `.stc-config` does not exist
- local `git config core.commentChar` is not set

Command:
- Developer runs `stc init`

Before:
- `.stc-config` -> absent
- `.gitignore` ->
  ```txt
````

* `git config --local core.commentChar` -> unset

After:

* `.stc-config` ->

  ```txt
  baseBranch=main
  commentChar=;
  ```
* `.gitignore` ->

  ```txt
  .stc/
  ```
* `git config --local core.commentChar` -> `;`

Outcome:

* repository is ready for `stc` workflow with local safe defaults
* existing repo content is preserved

````

Вот это уже **визуализируемая спека**.  
Теперь можно реально “увидеть”, что происходит.

---

## Очень важный момент

Это не просто “пример ради примера”.

Это на самом деле один из самых полезных видов спецификации, потому что он даёт:

- mental model
- test fixture seed
- основу для e2e
- основу для docs
- основу для agent reasoning

То есть один хороший before/after snapshot часто полезнее 10 абстрактных буллетов.

---

## Как это связано с AC

Очень просто:

### Scenario Example
показывает **один конкретный экземпляр**

### AC
описывает **общее правило**

Например:

**Example says**
- `.stc-config` absent → file created
- `.gitignore` empty → `.stc/` appended
- `core.commentChar` unset → `;`

**AC says**
- `stc init` creates required local `stc` config if absent
- changes to repo/Git config are additive and non-destructive
- initialization sets safe local defaults when config is missing
- command is safe to re-run

То есть example — это **illustration**.  
AC — это **contract**.

---

## Я бы ещё усилил AC, чтобы там было меньше тумана

Сейчас у тебя AC слишком общие.

Вместо:

- Running initialization in a Git repository creates required `stc` files.

лучше:

- Running `stc init` inside a Git repository creates `.stc-config` when it does not already exist.
- Running `stc init` may append required `stc` ignore entries to `.gitignore` if they are missing.
- Running `stc init` may set local `core.commentChar` when local repo configuration does not already define a compatible value.
- Initialization is additive and non-destructive to unrelated existing files and Git settings.
- Re-running initialization does not duplicate entries or corrupt prior setup.
- On success, CLI prints which artifacts were created, changed, or left unchanged.

Вот теперь AC уже не абстрактная вата.

---

## Ещё лучше: мыслить как state transition

Ты буквально описываешь фичу как:

**Preconditions → Action → Postconditions**

Это очень сильная модель.

Для CLI/file-based tools она часто лучше, чем просто “user story”.

Можно даже формализовать:

```md
## State Transition

Preconditions:
- Git repository exists
- `.stc-config` is absent
- `.gitignore` exists
- local `core.commentChar` is unset

Action:
- run `stc init`

Postconditions:
- `.stc-config` exists with defaults
- `.gitignore` contains required `stc` ignore entries
- local `core.commentChar` is set to `;`
````

Это особенно хорошо для агентов, потому что они начинают видеть не “текст”, а **операцию над состоянием системы**.

---

## Моя рекомендация

Для твоих product specs я бы зафиксировал такой принцип:

### 1. Problem / Goal / Intent

зачем фича существует

### 2. Scenarios

кто использует и в каком потоке

### 3. Artifacts in Scope

какие сущности/файлы/модели участвуют

### 4. Scenario Examples or State Transitions

1–2 concrete before/after snapshots

### 5. Non-goals

что специально не покрываем

### 6. Acceptance Criteria

короткие проверяемые statements

---

## Самый короткий ответ на твой вопрос

* **Идея хорошая и очень полезная**
* **это не AC**
* **это отдельная секция типа `Artifacts in Scope` + `Scenario Examples`**
* **делать это должен автор спеки**
* **особенно важно для CLI / file-based / git-based tools**
* **иначе спек читается, но не визуализируется**

Я бы даже сказал жёстче: если после чтения спеки нельзя мысленно ответить на вопрос
**“что именно существует до, что команда делает, и что существует после?”**,
то спека ещё слишком абстрактная.

