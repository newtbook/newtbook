use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=frontend/src");
    println!("cargo:rerun-if-changed=frontend/public");
    println!("cargo:rerun-if-changed=frontend/index.html");
    println!("cargo:rerun-if-changed=frontend/package.json");

    let dist_index = Path::new("frontend/dist/index.html");
    if dist_index.exists() && std::env::var("NEWTBOOK_REBUILD_FRONTEND").is_err() {
        return;
    }

    let frontend_pkg = Path::new("frontend/package.json");
    if !frontend_pkg.exists() {
        panic!("frontend/dist/index.html is missing and frontend/package.json was not found");
    }

    let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };

    if !Path::new("frontend/node_modules").exists() {
        let install_args: &[&str] = if Path::new("frontend/package-lock.json").exists() {
            &["ci"]
        } else {
            &["install"]
        };
        let status = Command::new(npm)
            .args(install_args)
            .current_dir("frontend")
            .status()
            .expect(
                "Failed to invoke npm to install frontend dependencies (is Node.js installed?)",
            );
        if !status.success() {
            panic!(
                "Frontend dependency installation (`npm {}`) failed",
                install_args[0]
            );
        }
    }

    let build_status = Command::new(npm)
        .args(["run", "build"])
        .current_dir("frontend")
        .status()
        .expect("Failed to invoke `npm run build` in frontend/");
    if !build_status.success() {
        panic!("Frontend asset build (`npm run build`) failed");
    }
}
