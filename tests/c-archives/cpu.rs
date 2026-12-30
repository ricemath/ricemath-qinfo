//! Say whether this processor has the level of a C archive.
//! Usage: cpu <target> <level>. Exit 0: the level is present (or the level is baseline).
//! Exit 3: the level is x86-64-v4 and is missing (build the archive, do not run it).
//! Exit 1: the level is x86-64-v3 and is missing, or the arguments are wrong.

const V3: [&str; 8] = ["avx", "avx2", "bmi1", "bmi2", "f16c", "fma", "lzcnt", "movbe"];
const V4: [&str; 5] = ["avx512f", "avx512bw", "avx512cd", "avx512dq", "avx512vl"];

#[cfg(target_arch = "x86_64")]
fn has(name: &str) -> bool {
    match name {
        "avx" => std::arch::is_x86_feature_detected!("avx"),
        "avx2" => std::arch::is_x86_feature_detected!("avx2"),
        "bmi1" => std::arch::is_x86_feature_detected!("bmi1"),
        "bmi2" => std::arch::is_x86_feature_detected!("bmi2"),
        "f16c" => std::arch::is_x86_feature_detected!("f16c"),
        "fma" => std::arch::is_x86_feature_detected!("fma"),
        "lzcnt" => std::arch::is_x86_feature_detected!("lzcnt"),
        "movbe" => std::arch::is_x86_feature_detected!("movbe"),
        "avx512f" => std::arch::is_x86_feature_detected!("avx512f"),
        "avx512bw" => std::arch::is_x86_feature_detected!("avx512bw"),
        "avx512cd" => std::arch::is_x86_feature_detected!("avx512cd"),
        "avx512dq" => std::arch::is_x86_feature_detected!("avx512dq"),
        "avx512vl" => std::arch::is_x86_feature_detected!("avx512vl"),
        _ => false,
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn has(_name: &str) -> bool {
    false
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let level = args.get(2).map(String::as_str).unwrap_or("");
    let code = match level {
        "baseline" => 0,
        "x86-64-v3" => i32::from(!V3.iter().all(|f| has(f))),
        "x86-64-v4" => {
            if !V3.iter().all(|f| has(f)) {
                1
            } else if V4.iter().all(|f| has(f)) {
                0
            } else {
                3
            }
        }
        _ => 1,
    };
    std::process::exit(code);
}
