<h1 align="center">Ricense</h1>

<p align="center">
  <img src="https://img.shields.io/github/repo-size/nginxleafs/ricense" alt="Repository size">
  <img src="https://img.shields.io/github/license/nginxleafs/ricense" alt="Ricense">
  <img src="https://img.shields.io/badge/built_with-Rust-orange?logo=rust&logoColor=white" alt="Built with Rust">
</p>

<p align="center">A small terminal program that allows you to easily create various license files for your repository.</p>

## Supported licenses
  - [0BSD](licenses/0BSD)
  - [AFL-3.0](licenses/AFL-3.0)
  - [AGPL-3.0](licenses/AGPL-3.0)
  - [Apache-2.0](licenses/Apache-2.0)
  - [Artistic-2.0](licenses/Artistic-2.0)
  - [BSD-2-Clause](licenses/BSD-2-Clause)
  - [BSD-3-Clause](licenses/BSD-3-Clause)
  - [BSD-3-Clause-Clear](licenses/BSD-3-Clause-Clear)
  - [BSD-4-Clause](licenses/BSD-4-Clause)
  - [BSL-1.0](licenses/BSL-1.0)
  - [CC0-1.0](licenses/CC0-1.0)
  - [CC-BY-4.0](licenses/CC-BY-4.0)
  - [CC-BY-SA-4.0](licenses/CC-BY-SA-4.0)
  - [ECL-2.0](licenses/ECL-2.0)
  - [EPL-1.0](licenses/EPL-1.0)
  - [EPL-2.0](licenses/EPL-2.0)
  - [EUPL-1.1](licenses/EUPL-1.1)
  - [GPL-2.0](licenses/GPL-2.0)
  - [GPL-3.0](licenses/GPL-3.0)
  - [ISC](licenses/ISC)
  - [LGPL-2.1](licenses/LGPL-2.1)
  - [LGPL-3.0](licenses/LGPL-3.0)
  - [LPPL-1.3c](licenses/LPPL-1.3c)
  - [MIT](licenses/MIT)
  - [MPL-2.0](licenses/MPL-2.0)
  - [MS-PL](licenses/MS-PL)
  - [NCSA](licenses/NCSA)
  - [OFL-1.1](licenses/OFL-1.1)
  - [OSL-3.0](licenses/OSL-3.0)
  - [PostgreSQL](licenses/PostgreSQL)
  - [Unlicense](licenses/Unlicense)
  - [WTFPL](licenses/WTFPL)
  - [Zlib](licenses/Zlib)

## Installation
  Install [Rust](https://www.rust-lang.org/tools/install), then:
  ```bash
  git clone https://github.com/nginxleafs/ricense.git
  cd ricense
  cargo run --release
```

## Program
```bash
  Usage: ricense <COMMAND>

  Commands:
    list
    create
    help    Print this message or the help of the given subcommand(s)

  Options:
    -h, --help  Print help
```

## Usage
  - Create license in current directory: ```ricense <license>```
  - Create license in specified directory: ```ricense <license> <path>```
  - List all supported licenses: ```ricense list```
