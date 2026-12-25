use std::process::Command;

/// Build-time variable holding the Firebase desktop API key; `src/state.rs`
/// reads the same name with `option_env!`.
const FIREBASE_KEY_VAR: &str = "FIREBASE_DESKTOP_API_KEY";

/// Fail release builds that have no usable Firebase key, so a binary that
/// cannot sign anyone in is never shipped. Messages never include the value.
fn check_firebase_key() {
    println!("cargo:rerun-if-env-changed={FIREBASE_KEY_VAR}");

    let key = std::env::var(FIREBASE_KEY_VAR).unwrap_or_default();
    if key.chars().any(char::is_whitespace) {
        panic!("{FIREBASE_KEY_VAR} contains whitespace; check how the value was copied");
    }
    if !key.is_empty() {
        return;
    }
    // Custom profiles that inherit from release also report "release" here.
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        panic!("{FIREBASE_KEY_VAR} must be set for release builds; see README.md");
    }
    println!("cargo:warning={FIREBASE_KEY_VAR} is not set; sign-in will fail in this build");
}

fn main() {
    check_firebase_key();

    println!("cargo:rerun-if-changed=input.css");
    println!("cargo:rerun-if-changed=src/");

    #[cfg(windows)]
    let mut cmd = {
        let mut c = Command::new("cmd");
        c.args(["/C", "npx"]);
        c
    };
    #[cfg(not(windows))]
    let mut cmd = Command::new("npx");

    let status = cmd
        .args([
            "@tailwindcss/cli",
            "-i",
            "input.css",
            "-o",
            "tailwind.generated.css",
            "--minify",
        ])
        .status();

    let tailwind_out = std::path::Path::new("tailwind.generated.css");
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => panic!("tailwindcss exited with {s}"),
        Err(e) if tailwind_out.exists() => {
            eprintln!("cargo:warning=tailwindcss not found ({e}), using stale CSS");
        }
        Err(e) => panic!("tailwindcss not found ({e}) and no cached tailwind.generated.css"),
    }

    #[cfg(target_os = "linux")]
    println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN/../lib/linewise-desktop");

    #[cfg(target_os = "macos")]
    println!("cargo:rustc-link-arg=-Wl,-rpath,@executable_path/../Frameworks");

    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/icons/icon.ico");
        res.compile().expect("failed to compile Windows resources");
    }
}
