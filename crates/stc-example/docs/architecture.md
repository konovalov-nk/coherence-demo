Да — в Rust для CLI есть довольно узнаваемый паттерн, но не один “официальный `routes.rb`”. Самое близкое к роутеру — это **`clap`-парсер с enum subcommands**, где верхний `Cli` держит поле `command`, а дальше ты матчишь по `Commands::{...}` и делегируешь выполнение. `Cargo` сам по себе тоже ожидает привычный layout: `src/main.rs` как binary entrypoint, `src/lib.rs` как library crate, а дополнительные бинарники — в `src/bin/`. Плюс в Rust Book прямо рекомендуют держать `main.rs` тонким, а основную логику выносить в `lib.rs`, потому что так проще с интеграционными тестами. ([Docs.rs][1])

Для твоего mental model я бы думал так:

* **`main.rs`** = process bootstrap
* **`cli.rs`** = declaration of the command surface
* **`cmd/*`** = adapters from parsed CLI args to app logic
* **`lib.rs` + domain-ish modules** = реальная логика тулзы

То есть closest equivalent to `routes.rb` у тебя не `main.rs`, а именно **`cli.rs` + `Commands` enum**. Там должен быть весь публичный surface area тулзы: `init`, `prepare`, `msg build`, `verify`, и так далее. А `main.rs` ideally только делает parse → dispatch → pretty error/exit code. Это не жёсткое правило языка, а просто самый здоровый паттерн для растущего CLI. ([Docs.rs][1])

Твоя текущая структура уже нормальная:

```txt
src/
  cli.rs
  cmd/
    init.rs
    verify.rs
    msg/
      build.rs
      template.rs
  main.rs
```

Но я бы довольно рано сделал ещё один шаг и вынес **бизнес-логику из `cmd/`**. Иначе `cmd/init.rs` быстро станет “god file”, где вперемешку:

* clap args
* fs changes
* git config
* default assets
* printing
* validation

А потом это тяжело тестировать.

Я бы целился примерно в такое:

```txt
src/
  main.rs
  cli.rs
  lib.rs

  cmd/
    init.rs
    prepare.rs
    verify.rs
    msg/
      build.rs
      template.rs

  app/
    init.rs
    prepare.rs
    verify.rs
    msg_build.rs

  git/
    config.rs
    branch.rs

  config/
    stc_config.rs

  assets/
    templates.rs

  error.rs
```

Смысл такой:

* `cmd/init.rs` — разобрал аргументы, вызвал `app::init::run(...)`
* `app/init.rs` — orchestration use case
* `git/config.rs` — read/write `core.commentChar`
* `config/stc_config.rs` — read/write `.stc-config`
* `assets/templates.rs` — загрузка default files
* `error.rs` — единый error type

То есть `cmd/*` — это не место, где “живёт фича”. Это **CLI adapter layer**.

Я бы ещё разделил уровни ответственности так:

```rust
// cli.rs
#[derive(clap::Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(clap::Subcommand)]
pub enum Commands {
    Init(cmd::init::InitArgs),
    Prepare(cmd::prepare::PrepareArgs),
    Verify(cmd::verify::VerifyArgs),
    Msg(cmd::msg::MsgCommands),
}
```

```rust
// main.rs
fn main() -> anyhow::Result<()> {
    let cli = cli::Cli::parse();
    stacked_commits::run(cli)
}
```

```rust
// lib.rs
pub fn run(cli: cli::Cli) -> anyhow::Result<()> {
    match cli.command {
        cli::Commands::Init(args) => cmd::init::run(args),
        cli::Commands::Prepare(args) => cmd::prepare::run(args),
        cli::Commands::Verify(args) => cmd::verify::run(args),
        cli::Commands::Msg(args) => cmd::msg::run(args),
    }
}
```

Вот это уже очень похоже на “роутинг”.

Мой совет конкретно для `stacked-commits`:

1. **Оставь `cli.rs` как единую карту команд.**
   Это и будет твой `routes.rb`.

2. **Сделай `main.rs` максимально тонким.**
   Просто parse + call + exit.

3. **Добавь `lib.rs` уже сейчас.**
   Даже если проект маленький. Для CLI это почти всегда окупается.

4. **Держи `cmd/*` тонкими.**
   Там не должно быть много git/fs логики.

5. **Группируй по capability, не по технике.**
   `cmd/msg/build.rs` — ок.
   `utils.rs`, `helpers.rs`, `common.rs` — обычно начало мусорки.

Кстати, у тебя уже есть `cmd/msg/common.rs` — я бы за ним следил очень внимательно. Такие файлы почти всегда через месяц превращаются в “кладбище непонятно чего”. Лучше назвать по смыслу: `message_context.rs`, `template_defaults.rs`, `render.rs`, что-то такое.

Если совсем коротко:
**в Rust CLI “entrypoint to what the tool can do” обычно = `clap` command tree, чаще всего `Cli` struct + `Commands` enum.**
А лучший next step для твоего репо — **добавить `src/lib.rs` и сделать `cli.rs` твоим canonical command map**.

[1]: https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html?utm_source=chatgpt.com "clap::_derive::_tutorial - Rust"
