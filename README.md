A cross-platform RPC client/server designed for use in sensor networks of smart devices. Currently, this is a minimal implementation in Rust that can run on both Embassy and Tokio to facilitate data exchange. The library is built to be as transport-agnostic as possible; connection-establishment primitives—for both server and client—as well as the connections themselves, are defined as traits that implement the basic semantics of Berkeley sockets. In this implementation, a "connection" can represent virtually anything, including an MQTT broker message queue. The communication protocol is based on nested Protobuf messages, where the library handles the RPC call wrappers, while the client code is responsible for defining the messages for specific methods.

Future development will include the following enhancements:
- Implementation of optional transport-layer delivery control
- Delivery management strategies
- Sequential messaging
- Event transmission
- Transmission of reactive streams (asynchronous/time-decoupled streams)
- Transitioning the Embassy-based code to utilize a heap-based Allocator Pool (via the Allocator API)
- Remove dependency from critical_section on PC