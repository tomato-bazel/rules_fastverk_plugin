use std::{env, path::PathBuf, process::Command};

fn main() {
    let descriptor = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("fixture.pb");
    let status = Command::new(env::var_os("PROTOC").expect("PROTOC"))
        .arg("--proto_path=.")
        .arg("--descriptor_set_out")
        .arg(descriptor)
        .arg("fixture.proto")
        .status()
        .expect("run protoc");
    assert!(status.success(), "protoc failed with {status}");
}
