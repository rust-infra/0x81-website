fn main() -> Result<(), Box<dyn std::error::Error>> {
    micro_build::Builder::new()
        .include("proto")
        .compile_proto("proto/common/v1/result.proto")
        .compile_proto("proto/inkspeak/v1/model.proto")
        .compile_proto("proto/inkspeak/v1/vocabulary.proto")
        .compile_proto("proto/inkspeak/v1/settings.proto")
        .compile_proto("proto/inkspeak/v1/coach.proto")
        .compile_proto("proto/inkspeak/v1/podcast.proto")
        .compile_proto("proto/inkspeak/v1/type.proto")
        .compile_proto("proto/inkspeak/v1/health.proto")
        .emit_json(true)
        .compile()?;
    for path in [
        "proto/common/v1/result.proto",
        "proto/inkspeak/v1/model.proto",
        "proto/inkspeak/v1/vocabulary.proto",
        "proto/inkspeak/v1/settings.proto",
        "proto/inkspeak/v1/coach.proto",
        "proto/inkspeak/v1/podcast.proto",
        "proto/inkspeak/v1/type.proto",
        "proto/inkspeak/v1/health.proto",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    Ok(())
}
