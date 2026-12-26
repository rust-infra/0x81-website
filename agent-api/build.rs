fn main() -> Result<(), Box<dyn std::error::Error>> {
    micro_build::Builder::new()
        .include("proto")
        .compile_proto("proto/agent/v1/agent.proto")
        .emit_json(true)
        .compile()?;
    println!("cargo:rerun-if-changed=proto/agent/v1/agent.proto");
    Ok(())
}
