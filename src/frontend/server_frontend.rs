use crate::prelude::*;
use async_trait::async_trait;

/// Result of the RPC call
pub enum MethodCallResult {
    /// Successful completion of an RPC call, contains a serialized response
    /// body
    Sucess(Vec<u8>),

    /// A business-level error, where the first argument is an error code,
    /// and the second is its text representation or message
    Error(u32, String)
}

/// Contract for the implementation of the server frontend
#[async_trait]
pub trait ServerFrontend: Sync + Send + 'static {

    /// Process the incoming RPC call. The implementation should in this method 
    /// implement the selector calls specific implementations by method name 
    /// 
    /// # Example 
    /// ``` 
    /// async fn call(&self, method: &str, arg: &Option<Vec<u8>>) -> MethodCallResult { 
    /// match method { 
    /// "some_method" => self.some_method(arg).await, 
    /// _ => MethodCallResult::Error(0, "UnsupportedMethod".into()) 
    /// } 
    /// ``` 
    /// 
    /// # Arguments 
    /// `method` - name of the RPC method 
    /// `arg` - the contents of the argument, in the current server
    ///  implementation, process unmarshalling takes over the implementation
    ///  code 
    /// 
    /// # Returns - the result of the method execution, the process of
    ///  marshaling the response body takes on your own implementation 
    ///
    async fn call(&self, method: &str, arg: &Option<Vec<u8>>) -> MethodCallResult;
}