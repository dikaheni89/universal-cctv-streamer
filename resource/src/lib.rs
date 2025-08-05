pub fn hello() -> &'static str {
    "Hello from rstreamer::core"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello() {
        assert_eq!(hello(), "Hello from rstreamer::core");
    }
}
