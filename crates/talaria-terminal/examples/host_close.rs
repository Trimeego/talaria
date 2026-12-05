//! Ends terminals in one host: `host_close <socket file name> <id>…`.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let path = talaria_terminal::client::default_socket_path().with_file_name(&a[1]);
    for id in &a[2..] {
        println!("{id}: {:?}", talaria_terminal::client::close(&path, id));
    }
}
