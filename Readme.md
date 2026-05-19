# Broadcast Chat

![](./images/Screenshot%20(761).png)
![](./images/Screenshot%20(762).png)
![](./images/Screenshot%20(763).png)
![](./images/Screenshot%20(764).png)

Cara run:
1. Buka terminal, lalu masuk ke folder `broadcast_chat`
2. Jalankan command `cargo run --bin server` untuk menjalankan server
3. Buka terminal baru, lalu masuk ke folder `broadcast_chat`
4. Jalankan command `cargo run --bin client` untuk menjalankan client pertama
5. Buka terminal baru, lalu masuk ke folder `broadcast_chat`
6. Jalankan command `cargo run --bin client` untuk menjalankan client kedua
7. Ketik pesan di salah satu client, lalu tekan enter untuk mengirim pesan tersebut ke server
8. Pesan yang dikirim akan diterima oleh semua client yang terhubung ke server

Ketika ketik pesan di salah satu client, maka pesan tersebut akan dikirim ke server, dan server akan mengirimkan pesan tersebut ke semua client yang terhubung, termasuk client yang mengirim pesan tersebut. Sehingga, semua client akan menerima pesan yang sama.

# Eksperimen 2.2

2. Ya, server.rs juga menggunakan websocket protocol, sehingga port yang digunakan harus sama dengan port yang digunakan di client.rs. Jika port yang digunakan di server.rs adalah 8080, maka port yang digunakan di client.rs juga harus 8080. Tepatnya, ini didefinisikan di fungsi main() di kedua file tersebut. 

# Eksperimen 2.3

![](./images/Screenshot%20(765).png)
![](./images/Screenshot%20(766).png)

3. Saya mencari bagian dari kode yang menampilkan pesan. Setelah saya menemukan bagian tersebut, saya memodifikasi kode tersebut agar menampilkan alamat IP dan port dari client yang mengirim pesan. Saya menggunakan metode split_once() untuk memisahkan alamat IP dan port dari pesan yang dikirim oleh client. Setelah itu, saya menggunakan metode rsplit_once() untuk memisahkan alamat IP dan port dari string yang berisi alamat IP dan port. Terakhir, saya menampilkan alamat IP, port, dan pesan yang dikirim oleh client.