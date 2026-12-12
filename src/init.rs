use ellis_std::collections::Config;

use crate::config;

use crate::cli::*;
use crate::help::*;
use crate::mode::*;
use crate::splash::*;
use crate::version::*;
use crate::web::*;

///////////// Run

pub fn run() {
  log::info!("{}",version());
  let config: Config = config::init();
  log::info!("{}",config);
  let mode: Mode = Mode::mode();
  match mode {
    Mode::CLI => {
      println!("{}",splash());
      println!("{}",version());
      let mut cli: CLI = CLI::new(&config);
      cli.analyze();
    },
    Mode::Web => {
      println!("{}",splash());
      println!("{}",version());
      let mut web: Web = Web::new(&config);
      web.listen();
    },
    Mode::Help => {
      let help: Help = Help::new(&config);
      println!("{}",help);
    },
    Mode::Version => {
      println!("{}",version());
    },
  }
}
