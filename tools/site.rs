use std::{env, fs, io, path::Path, process::Command};

pub fn build() -> Result<(), Box<dyn std::error::Error>> {
    let os = match env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        os => os,
    };
    let arch = match env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "ia32",
        arch => arch,
    };
    let executable = if cfg!(windows) {
        "esbuild.exe"
    } else {
        "bin/esbuild"
    };
    let program = match env::var_os("ESBUILD_BINARY_PATH") {
        Some(path) => std::path::PathBuf::from(path),
        None => {
            let package = Path::new("node_modules/esbuild").canonicalize()?;
            package
                .parent()
                .ok_or_else(|| io::Error::other("Missing esbuild dependency directory"))?
                .join("@esbuild")
                .join(format!("{os}-{arch}"))
                .join(executable)
        }
    };
    let output = Path::new("dist/assets");
    if output.exists() {
        fs::remove_dir_all(output)?;
    }
    let status = Command::new(program)
        .args([
            "src/main.js",
            "--bundle",
            "--minify",
            "--format=esm",
            "--target=esnext",
            "--splitting",
            "--external:node:worker_threads",
            "--outdir=dist/assets",
            "src/style.css",
            "--loader:.wasm=file",
            "--entry-names=[name]-[hash]",
            "--legal-comments=inline",
        ])
        .status()?;
    if !status.success() {
        return Err(io::Error::other("Maple Run Fable bundle failed").into());
    }
    let template = fs::read_to_string("index.html")?;
    let entry = r#"<script type="module" src="/src/main.js"></script>"#;
    if !template.contains(entry) {
        return Err(io::Error::other("Missing Maple Run Fable entry point").into());
    }
    let bundle = |prefix: &str, suffix: &str| -> io::Result<String> {
        let mut matches = fs::read_dir("dist/assets")?
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with(prefix) && name.ends_with(suffix));
        matches
            .next()
            .ok_or_else(|| io::Error::other("Missing bundle"))
    };
    let html = template
        .replace(
            "/src/main.js",
            &format!("./assets/{}", bundle("main-", ".js")?),
        )
        .replace(
            "/src/style.css",
            &format!("./assets/{}", bundle("style-", ".css")?),
        );
    fs::write("dist/index.html", html)?;
    copy_tree(Path::new("public"), Path::new("dist"))?;
    Ok(())
}
fn copy_tree(source: &Path, destination: &Path) -> io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let output = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &output)?;
        } else if entry.file_type()?.is_file() {
            fs::copy(entry.path(), output)?;
        }
    }
    Ok(())
}
