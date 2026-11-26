enum ResultCommand {
    End(String),
    Next(String),
    Unsupport
}

trait Command {
    const NAME: &'static str;
    fn start() -> Result<ResultCommand, String>;
    fn continuation(args: ResultCommand) -> Result<ResultCommand, String>;
}

pub struct CommandMeta {
    pub name: &'static str,
    pub start: fn() -> Result<ResultCommand, String>,
    pub continuation: fn(ResultCommand) -> Result<ResultCommand, String>,
}

pub const fn register<C: Command>() -> CommandMeta {
    CommandMeta {
        name: C::NAME,
        start: C::start,
        continuation: C::continuation,
    }
}

struct HealthCheck;
impl Command for HealthCheck {
    const NAME: &'static str = "healthcheck";

    fn start() -> Result<ResultCommand, String> {
        Ok(ResultCommand::End("Ok".to_string()))
    }

    fn continuation(_args: ResultCommand) -> Result<ResultCommand, String> {
        Ok(ResultCommand::Unsupport)
    }
}

pub const COMMANDS: &[CommandMeta] = &[
    register::<HealthCheck>(),
];

#[test]
fn practice() {
    HealthCheck::start();
}