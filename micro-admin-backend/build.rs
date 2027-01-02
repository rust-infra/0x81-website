fn main() -> Result<(), Box<dyn std::error::Error>> {
    micro_build::Builder::new()
        .include("proto")
        .compile_proto("proto/common/v1/result.proto")
        .compile_proto("proto/admin/v1/model.proto")
        .compile_proto("proto/admin/v1/admin.proto")
        .compile_proto("proto/admin/v1/vocabulary.proto")
        .compile_proto("proto/admin/v1/user.proto")
        .compile_proto("proto/admin/v1/settings.proto")
        .compile_proto("proto/admin/v1/config.proto")
        .compile_proto("proto/admin/v1/collect.proto")
        .compile_proto("proto/admin/v1/rehearse.proto")
        .emit_json(true)
        .compile()?;
    for path in [
        "proto/common/v1/result.proto",
        "proto/admin/v1/model.proto",
        "proto/admin/v1/admin.proto",
        "proto/admin/v1/vocabulary.proto",
        "proto/admin/v1/user.proto",
        "proto/admin/v1/settings.proto",
        "proto/admin/v1/config.proto",
        "proto/admin/v1/collect.proto",
        "proto/admin/v1/rehearse.proto",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    Ok(())
}
