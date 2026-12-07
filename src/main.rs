mod app;
mod parser;
use app::App;

fn main() -> anyhow::Result<()> {
    App::run()
}
