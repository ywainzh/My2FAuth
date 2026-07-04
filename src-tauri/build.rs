fn main() {
    let protoc = protoc_bin_vendored::protoc_bin_path()
        .expect("failed to locate vendored protoc");
    std::env::set_var("PROTOC", protoc);
    prost_build::compile_protos(&["proto/google_auth.proto"], &["proto"])
        .expect("failed to compile Google Authenticator protobuf");
    tauri_build::build();
}
