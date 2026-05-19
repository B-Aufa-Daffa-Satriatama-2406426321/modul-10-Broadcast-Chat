1. 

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