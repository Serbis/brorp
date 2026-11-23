// use micropb_gen::Config;

// const RPC_REQUEST_CALL_MAX: u32 = 64;      // string call
// const RPC_REQUEST_DATA_MAX: u32 = 1024;    // optional bytes data
// const RPC_SUCCESS_DATA_MAX: u32 = 1024;    // bytes data
// const RPC_ERROR_MESSAGE_MAX: u32 = 256;    // string message

fn main() {
  println!("cargo:rerun-if-changed=proto/rpc.proto");
  println!("cargo:rerun-if-changed=proto/");
  
  let out_dir = std::path::PathBuf::from("src/proto");
  std::fs::create_dir_all(&out_dir).unwrap();
  
  prost_build::Config::new()
      .out_dir(out_dir)
      .compile_protos(&["proto/rpc.proto"], &["proto/"])
      .unwrap();
  
  // let mut generator = micropb_gen::Generator::new();
  
  // generator.use_container_heapless();
  
  // // RpcRequest.call: string
  // generator.configure(
  //     ".rpc.RpcRequest.call",
  //     Config::new().max_bytes(RPC_REQUEST_CALL_MAX),
  // );

  // // RpcRequest.data: optional bytes
  // generator.configure(
  //     ".rpc.RpcRequest.data",
  //     Config::new().max_bytes(RPC_REQUEST_DATA_MAX),
  // );

  // // RpcSuccess.data: bytes
  // generator.configure(
  //     ".rpc.RpcSuccess.data",
  //     Config::new().max_bytes(RPC_SUCCESS_DATA_MAX),
  // );

  // // RpcError.message: string
  // generator.configure(
  //     ".rpc.RpcError.message",
  //     Config::new().max_bytes(RPC_ERROR_MESSAGE_MAX),
  // );

  // generator.compile_protos(&["proto/rpc.proto"], "src/proto/rpc.rs").unwrap();
  
}