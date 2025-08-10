#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Chat exporter library is ready!");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_library_compilation() {
        assert!(true);
    }
}
