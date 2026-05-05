# REFLECTION

## 1. What are the key differences between unary, server streaming, and bi-directional streaming RPC (Remote Procedure Call) methods, and in what scenarios would each be most suitable?

**Unary RPC**

1 request 1 response
Cocok untuk login, query data sederhana

**Server streaming**

1 request banyak response
Cocok untuk notifikasi, data besar (log, transaksi)

**Bidirectional streaming**

banyak request banyak response (real-time)
Cocok untuk chat, live tracking, multiplayer

Intinya semakin “real-time”, semakin cocok pakai streaming

## 2. What are the potential security considerations involved in implementing a gRPC service in Rust, particularly regarding authentication, authorization, and data encryption?


**Resiko:**

- token bocor

- man-in-the-middle (kalau tanpa TLS)

- akses tanpa kontrol

## 3. What are the potential challenges or issues that may arise when handling bidirectional streaming in Rust gRPC, especially in scenarios like chat applications?

- Sinkronisasi antara client dengan server

- Handling disconnect

- Backpressure (data terlalu cepat)

- Race condition (multi-thread async)

- Memory leak kalau stream tidak ditutup

Chat kelihatan sederhana, tapi concurrency-nya kompleks

## 4. What are the advantages and disadvantages of using the `tokio_stream::wrappers::ReceiverStream` for streaming responses in Rust gRPC services?


**Kelebihan**

- Mudah dipakai

- Integrasi langsung dengan channel (mpsc) 

- Cocok untuk async streaming

**Kekurangan**

- Bergantung pada channel buffer
Bisa bottleneck

- Tidak cocok untuk high-throughput ekstrem

## 5. In what ways could the Rust gRPC code be structured to facilitate code reuse and modularity, promoting maintainability and extensibility over time?

**Best practice:**

Pisahkan:

- proto -> definisi
- service -> logic
- handler -> implementasi RPC
- Gunakan trait & interface
- Pisahkan business logic dari transport layer

Jangan campur logic + gRPC di satu file

## 6. In the **MyPaymentService** implementation, what additional steps might be necessary to handle more complex payment processing logic?


**Tambahan yang dibutuhkan:**

- Validasi input
- Integrasi payment gateway
- Retry & error handling
- Logging & auditing
- Transaction management (ACID)
- Fraud detection


## 7. What impact does the adoption of gRPC as a communication protocol have on the overall architecture and design of distributed systems, particularly in terms of interoperability with other technologies and platforms?


**Keuntungan**
- High performance (binary + HTTP/2)
- Strong contract (proto)
- Cocok untuk microservices

**Tantangan**
- Tidak human-readable
- Interoperability butuh tooling
- Debug lebih sulit dibanding REST

## 8. What are the advantages and disadvantages of using HTTP/2, the underlying protocol for gRPC, compared to HTTP/1.1 or HTTP/1.1 with WebSocket for REST APIs?

### **HTTP/2 (gRPC)**

**Keuntungan**

- Multiplexing
- Streaming native
- Lebih efisien

**Kelemahan**
- Lebih kompleks
- Tidak semua tool support

### **HTTP/1.1 (REST)**

**Keuntungan**
- Simple
- Universal

**Kelemahan**
- Overhead tinggi
- Tidak real-time

### **WebSocket**

**Keuntungan**
- Real-time

**Kelemahan**
- Tidak punya struktur seperti gRPC
- Manual handling lebih ribet

## 9. How does the request-response model of REST APIs contrast with the bidirectional streaming capabilities of gRPC in terms of real-time communication and responsiveness?

REST: request -> response -> selesai

gRPC streaming: komunikasi terus berjalan

gRPC jauh lebih:

- real-time
- responsif
- efisien untuk data kontinu

## 10. What are the implications of the schema-based approach of gRPC, using Protocol Buffers, compared to the more flexible, schema-less nature of JSON in REST API payloads?

### **Protobuf (gRPC)**

**Keuntungan**
- Cepat (binary)
- Tipe data jelas
- Hemat bandwidth

**Kelemahan**
- Tidak readable
- Harus compile schema

### **JSON (REST)**

**Keuntungan**
- Fleksibel
- Mudah dibaca

**Kelemahan**
- Lebih besar
- Tidak strict (rawan error)