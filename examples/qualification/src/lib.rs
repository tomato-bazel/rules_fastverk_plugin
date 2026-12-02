pub fn descriptor() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/fixture.pb"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn descriptor_contains_fixture_message() {
        assert!(super::descriptor()
            .windows(b"Fixture".len())
            .any(|name| name == b"Fixture"));
    }
}
