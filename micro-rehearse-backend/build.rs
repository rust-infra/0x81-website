fn main() -> Result<(), Box<dyn std::error::Error>> {
    micro_build::Builder::new()
        .include("proto")
        .compile_proto("proto/common/v1/result.proto")
        .compile_proto("proto/rehearse/v1/model.proto")
        .compile_proto("proto/rehearse/v1/coach.proto")
        .compile_proto("proto/rehearse/v1/scenario.proto")
        .compile_proto("proto/rehearse/v1/material.proto")
        .compile_proto("proto/rehearse/v1/user_settings.proto")
        .compile_proto("proto/rehearse/v1/podcast.proto")
        .compile_proto("proto/rehearse/v1/health.proto")
        .emit_json(true)
        .compile()?;
    for path in [
        "proto/common/v1/result.proto",
        "proto/rehearse/v1/model.proto",
        "proto/rehearse/v1/coach.proto",
        "proto/rehearse/v1/scenario.proto",
        "proto/rehearse/v1/material.proto",
        "proto/rehearse/v1/user_settings.proto",
        "proto/rehearse/v1/podcast.proto",
        "proto/rehearse/v1/health.proto",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    Ok(())
}
