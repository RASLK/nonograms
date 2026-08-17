fn main() {
    let version_code = std::env::var("NONOGRAMS_VERSION_CODE").unwrap_or_else(|_| "1".into());
    println!("cargo:rustc-env=NONOGRAMS_VERSION_CODE={version_code}");
    println!("cargo:rerun-if-env-changed=NONOGRAMS_VERSION_CODE");
    if let Ok(repo) = std::env::var("NONOGRAMS_GITHUB_REPO") {
        println!("cargo:rustc-env=NONOGRAMS_GITHUB_REPO={repo}");
    }
    println!("cargo:rerun-if-env-changed=NONOGRAMS_GITHUB_REPO");
    slint_build::compile("ui/app.slint").expect("compile Slint UI");
}
