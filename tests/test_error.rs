use ::cobs2::Error;

#[test]
fn test_error_display() {
    assert_eq!(
        Error::OutputBufferTooSmall.to_string(),
        "Output buffer is too small"
    );
    assert_eq!(
        Error::ZeroInEncodedData.to_string(),
        "Zero found in encoded input data"
    );
    assert_eq!(
        Error::TruncatedEncodedData.to_string(),
        "Unexpected end of encoded input data"
    );
}

#[cfg(feature = "std")]
#[test]
fn test_error_is_std_error() {
    // Error can be used as a std::error::Error, eg boxed, or with the ? operator.
    fn decode() -> std::result::Result<Vec<u8>, Box<dyn std::error::Error>> {
        Ok(::cobs2::cobs::decode_vector(b"\x05AAA")?)
    }
    let err = decode().unwrap_err();
    assert_eq!(err.to_string(), "Unexpected end of encoded input data");
    assert!(err.source().is_none());
}
