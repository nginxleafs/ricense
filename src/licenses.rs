use anyhow::Context;
use expanduser::expanduser;
use std::fs::write;

pub fn get_license(name: &str) -> Option<&'static str> {
    match name {
        "AFL-3.0" => Some(include_str!("../licenses/AFL-3.0")),
        "Apache-2.0" => Some(include_str!("../licenses/Apache-2.0")),
        "Artistic-2.0" => Some(include_str!("../licenses/Artistic-2.0")),
        "BSL-1.0" => Some(include_str!("../licenses/BSL-1.0")),
        "BSD-2-Clause" => Some(include_str!("../licenses/BSD-2-Clause")),
        "BSD-3-Clause" => Some(include_str!("../licenses/BSD-3-Clause")),
        "BSD-3-Clause-Clear" => Some(include_str!("../licenses/BSD-3-Clause-Clear")),
        "BSD-4-Clause" => Some(include_str!("../licenses/BSD-4-Clause")),
        "CC-BY-4.0" => Some(include_str!("../licenses/CC-BY-4.0")),
        "CC-BY-SA-4.0" => Some(include_str!("../licenses/CC-BY-SA-4.0")),
        "CC0-1.0" => Some(include_str!("../licenses/CC0-1.0")),
        "ECL-2.0" => Some(include_str!("../licenses/ECL-2.0")),
        "EPL-1.0" => Some(include_str!("../licenses/EPL-1.0")),
        "EPL-2.0" => Some(include_str!("../licenses/EPL-2.0")),
        "EUPL-1.1" => Some(include_str!("../licenses/EUPL-1.1")),
        "MS-PL" => Some(include_str!("../licenses/MS-PL")),
        "OFL-1.1" => Some(include_str!("../licenses/OFL-1.1")),
        "OSL-3.0" => Some(include_str!("../licenses/OSL-3.0")),
        "PostgreSQL" => Some(include_str!("../licenses/PostgreSQL")),
        "WTFPL" => Some(include_str!("../licenses/WTFPL")),
        "0BSD" => Some(include_str!("../licenses/0BSD")),
        "MIT" => Some(include_str!("../licenses/MIT")),
        "MPL-2.0" => Some(include_str!("../licenses/MPL-2.0")),
        "GPL-2.0" => Some(include_str!("../licenses/GPL-2.0")),
        "GPL-3.0" => Some(include_str!("../licenses/GPL-3.0")),
        "LGPL-2.1" => Some(include_str!("../licenses/LGPL-2.1")),
        "LGPL-3.0" => Some(include_str!("../licenses/LGPL-3.0")),
        "LPPL-1.3c" => Some(include_str!("../licenses/LPPL-1.3c")),
        "AGPL-3.0" => Some(include_str!("../licenses/AGPL-3.0")),
        "ISC" => Some(include_str!("../licenses/ISC")),
        "Unlicense" => Some(include_str!("../licenses/Unlicense")),
        "Zlib" => Some(include_str!("../licenses/Zlib")),
        "NCSA" => Some(include_str!("../licenses/NCSA")),
        _ => None,
    }
}

pub static LICENSES: [&str; 33] = [
    "AFL-3.0",
    "Apache-2.0",
    "Artistic-2.0",
    "BSL-1.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "BSD-3-Clause-Clear",
    "BSD-4-Clause",
    "CC-BY-4.0",
    "CC-BY-SA-4.0",
    "CC0-1.0",
    "ECL-2.0",
    "EPL-1.0",
    "EPL-2.0",
    "EUPL-1.1",
    "MS-PL",
    "OFL-1.1",
    "OSL-3.0",
    "PostgreSQL",
    "WTFPL",
    "0BSD",
    "MIT",
    "MPL-2.0",
    "GPL-2.0",
    "GPL-3.0",
    "LGPL-2.1",
    "LGPL-3.0",
    "LPPL-1.3c",
    "AGPL-3.0",
    "ISC",
    "Unlicense",
    "Zlib",
    "NCSA",
];

pub fn collect_license_text(license_type: &str) -> anyhow::Result<&str> {
    let Some(license_text) = get_license(license_type) else {
        anyhow::bail!(
            "Unknown license: {license_type}\nSee all available licenses with 'ricense list'"
        )
    };
    Ok(license_text)
}

pub fn create_license(license_path: &str, license_text: &str) -> anyhow::Result<()> {
    let mut dst_path = expanduser(license_path)?;
    if dst_path.exists() && dst_path.is_dir() {
        dst_path = dst_path.join("LICENSE");
    }
    write(&dst_path, license_text).with_context(|| {
        format!(
            "Failed to write license file to path: {}",
            dst_path.display()
        )
    })
}
