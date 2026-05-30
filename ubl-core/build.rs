fn main() {
    prost_build::compile_protos(&["../proto/ubl-driver.proto"], &["../proto"])
        .expect("Failed to compile protobuf definitions");
}
