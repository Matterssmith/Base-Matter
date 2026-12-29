use std::env;

fn main() {
    println!("cargo:rerun-if-env-changed=MATTER_WA_BUILD_BRANCH");
    println!("cargo:rerun-if-env-changed=MATTER_WA_BUILD_SHA");

    let branch = env::var("MATTER_WA_BUILD_BRANCH").ok();
    let sha = env::var("MATTER_WA_BUILD_SHA").ok();
    match (branch, sha) {
        (None, None) => {}
        (Some(branch), Some(sha)) => {
            if !matches!(branch.as_str(), "stable" | "beta" | "alpha") {
                panic!("MATTER_WA_BUILD_BRANCH must be stable, beta or alpha");
            }
            if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                panic!(
                    "MATTER_WA_BUILD_SHA must be a 40-character hexadecimal runtime fingerprint"
                );
            }
            println!("cargo:rustc-env=MATTER_WA_BUILD_BRANCH={branch}");
            println!("cargo:rustc-env=MATTER_WA_BUILD_SHA={sha}");
        }
        _ => panic!("MATTER_WA_BUILD_BRANCH and MATTER_WA_BUILD_SHA must be set together"),
    }
}
