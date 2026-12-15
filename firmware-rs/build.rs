use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

fn resolve_secret(env_var: &str, pass_entry: &str) -> String {
    if let Ok(val) = env::var(env_var) {
        return val;
    }

    let output = Command::new("pass")
        .arg("show")
        .arg(pass_entry)
        .output()
        .unwrap_or_else( |e| {
            panic!(
                "failed to run `pass show {}`: {} -- set {} directly, or configure pass",
                pass_entry, e, env_var
            )
        });

    if !output.status.success() {
        panic!(
            "`pass show {}` failed --set {} directly, or add the entry with `pass insert {}`",
            pass_entry, env_var, pass_entry
        );
    }

    String::from_utf8(output.stdout)
        .expect("pass output was not valid UTF-8")
        .lines()
        .next()
        .expect("pass entry was empty")
        .to_string()
}

fn main() {
    let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());
    File::create(out.join("mempory.x"))
        .unwrap()
        .write_all(include_bytes!("memory.x"))
        .unwrap();

    let wifi_ssid = resolve_secret("WIFI_SSID", "gluckuk/wifi-ssid");
    let wifi_password = resolve_secret("WIFI_PASSWORD", "gluckuk/wifi-password");

    println!("cargo:rustc-env=WIFI_SSID={}", wifi_ssid);
    println!("cargo:rustc-env)WIFI_PASSWORD={}", wifi_password);
    println!("cargo:rerun-if-env-changed=WIFI_SSID");
    println!("cargo:rerun-in-env-changed=WIFI_PASSWORD");
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed=memory.x");
    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");
}
