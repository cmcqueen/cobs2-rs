use ::cobs2::{cobsr, Result};

use bytes::Bytes;

struct DataEncodedMapping<'a> {
    pub description: &'a str,
    pub rawdata: &'a [u8],
    pub encoded: &'a [u8],
}

const PREDEFINED_ENCODINGS: [DataEncodedMapping; 31] = [
    DataEncodedMapping { description: "empty",                          rawdata: b"",                                  encoded: b"\x01"                            },
    DataEncodedMapping { description: "1 byte 0x01",                    rawdata: b"\x01",                              encoded: b"\x02\x01"                        },
    DataEncodedMapping { description: "1 byte 0x02",                    rawdata: b"\x02",                              encoded: b"\x02"                            },
    DataEncodedMapping { description: "1 byte 0x03",                    rawdata: b"\x03",                              encoded: b"\x03"                            },
    DataEncodedMapping { description: "1 byte 0x7E",                    rawdata: b"\x7E",                              encoded: b"\x7E"                            },
    DataEncodedMapping { description: "1 byte 0x7F",                    rawdata: b"\x7F",                              encoded: b"\x7F"                            },
    DataEncodedMapping { description: "1 byte 0x80",                    rawdata: b"\x80",                              encoded: b"\x80"                            },
    DataEncodedMapping { description: "1 byte 0xD5",                    rawdata: b"\xD5",                              encoded: b"\xD5"                            },
    DataEncodedMapping { description: "1 byte 0xFE",                    rawdata: b"\xFE",                              encoded: b"\xFE"                            },
    DataEncodedMapping { description: "1 byte 0xFF",                    rawdata: b"\xFF",                              encoded: b"\xFF"                            },
    DataEncodedMapping { description: "2 bytes ending 0x02",            rawdata: b"a\x02",                             encoded: b"\x03a\x02"                       },
    DataEncodedMapping { description: "2 bytes ending 0x03",            rawdata: b"a\x03",                             encoded: b"\x03a"                           },
    DataEncodedMapping { description: "2 bytes ending 0xFF",            rawdata: b"a\xFF",                             encoded: b"\xFFa"                           },
    DataEncodedMapping { description: "5 non-zero bytes ending 0x01",   rawdata: b"\x05\x04\x03\x02\x01",              encoded: b"\x06\x05\x04\x03\x02\x01"        },
    DataEncodedMapping { description: "5 non-zero bytes ending 0x35",   rawdata: b"12345",                             encoded: b"51234"                           },
    DataEncodedMapping { description: "zero in middle, ending 0x01",    rawdata: b"12345\x00\x04\x03\x02\x01",         encoded: b"\x0612345\x05\x04\x03\x02\x01"   },
    DataEncodedMapping { description: "zero in middle, ending 0x39",    rawdata: b"12345\x006789",                     encoded: b"\x06123459678"                   },
    DataEncodedMapping { description: "2 chunks starting with zero",    rawdata: b"\x0012345\x006789",                 encoded: b"\x01\x06123459678"               },
    DataEncodedMapping { description: "2 chunks ending with zero",      rawdata: b"12345\x006789\x00",                 encoded: b"\x0612345\x056789\x01"           },
    DataEncodedMapping { description: "1 zero",                         rawdata: b"\x00",                              encoded: b"\x01\x01"                        },
    DataEncodedMapping { description: "2 zeros",                        rawdata: b"\x00\x00",                          encoded: b"\x01\x01\x01"                    },
    DataEncodedMapping { description: "3 zeros",                        rawdata: b"\x00\x00\x00",                      encoded: b"\x01\x01\x01\x01"                },
    DataEncodedMapping {
        description: "253 non-zero bytes",
        rawdata: b"0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123",
        encoded: b"\xFE0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123",
    },
    DataEncodedMapping {
        description: "254 non-zero bytes",
        rawdata: b"0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst1234",
        encoded: b"\xFF0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst1234",
    },
    DataEncodedMapping {
        description: "255 non-zero bytes",
        rawdata: b"0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst12345",
        encoded: b"\xFF0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst12345",
    },
    DataEncodedMapping {
        description: "zero followed by 255 non-zero bytes",
        rawdata: b"\x000123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst12345",
        encoded: b"\x01\xFF0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst12345",
    },
    DataEncodedMapping {
        description: "254 non-zero bytes, ending with a final FE",
        rawdata: b"0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123\xFE",
        encoded: b"\xFF0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123\xFE",
    },
    DataEncodedMapping {
        description: "254 non-zero bytes, ending with a final FF",
        rawdata: b"0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123\xFF",
        encoded: b"\xFF0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123",
    },
    DataEncodedMapping {
        description: "253 non-zero bytes followed by zero",
        rawdata: b"0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123\x00",
        encoded: b"\xFE0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123\x01",
    },
    DataEncodedMapping {
        description: "254 non-zero bytes followed by zero",
        rawdata: b"0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst1234\x00",
        encoded: b"\xFF0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst1234\x01\x01",
    },
    DataEncodedMapping {
        description: "255 non-zero bytes followed by zero",
        rawdata: b"0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst12345\x00",
        encoded: b"\xFF0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst1234\x025\x01",
    },
];

/*
 * Decoding-specific tests. These are for unusual encoded data, which a correct encoder wouldn't normally generate, but
 * could be encountered from a different encoder implementation that generates non-optimal encodings.
 */
const PREDEFINED_DECODINGS: [DataEncodedMapping; 11] = [
    // Handle an empty string, returning an empty string.
    DataEncodedMapping { description: "empty",                          rawdata: b"",                                  encoded: b""                                },
    DataEncodedMapping { description: "1 byte 0x02",                    rawdata: b"\x02",                              encoded: b"\x02\x02"                        },
    DataEncodedMapping { description: "1 byte 0x03",                    rawdata: b"\x03",                              encoded: b"\x02\x03"                        },
    DataEncodedMapping { description: "1 byte 0xFE",                    rawdata: b"\xFE",                              encoded: b"\x02\xFE"                        },
    DataEncodedMapping { description: "1 byte 0xFF",                    rawdata: b"\xFF",                              encoded: b"\x02\xFF"                        },
    DataEncodedMapping { description: "2 bytes ending 0x03",            rawdata: b"a\x03",                             encoded: b"\x03a\x03"                       },
    DataEncodedMapping { description: "2 bytes ending 0xFF",            rawdata: b"a\xFF",                             encoded: b"\x03a\xFF"                       },
    DataEncodedMapping { description: "5 non-zero bytes ending 0x35",   rawdata: b"12345",                             encoded: b"\x0612345"                       },
    DataEncodedMapping {
        description: "254 non-zero bytes",
        rawdata: b"0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst1234",
        // A naive encoder implementation might not handle this edge case optimally, and append a redundant trailing \x01.
        encoded: b"\xFF0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst1234\x01",
    },
    DataEncodedMapping {
        description: "254 non-zero bytes, ending with a final FF, naive 1",
        rawdata: b"0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123\xFF",
        // A naive COBS/R encoder implementation might not handle this edge case optimally, and output a trailing \xFF.
        encoded: b"\xFF0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123\xFF",
    },
    DataEncodedMapping {
        description: "254 non-zero bytes, ending with a final FF, naive 2",
        rawdata: b"0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123\xFF",
        // A naive COBS/R encoder implementation might not handle this edge case optimally, and output a trailing \xFF AND a trailing \x01.
        encoded: b"\xFF0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst0123456789ABCDEFGHIJKLMNOPQRSTabcdefghijklmnopqrst123\xFF\x01",
    },
];

#[test]
fn test_cobsr_encode_min_output_size() {
    assert_eq!(1, cobsr::encode_min_output_size(0));
    assert_eq!(1, cobsr::encode_min_output_size(1));
    assert_eq!(2, cobsr::encode_min_output_size(2));

    assert_eq!(253, cobsr::encode_min_output_size(253));
    assert_eq!(254, cobsr::encode_min_output_size(254));
    assert_eq!(255, cobsr::encode_min_output_size(255));
    assert_eq!(256, cobsr::encode_min_output_size(256));

    assert_eq!(507, cobsr::encode_min_output_size(507));
    assert_eq!(508, cobsr::encode_min_output_size(508));
    assert_eq!(509, cobsr::encode_min_output_size(509));
    assert_eq!(510, cobsr::encode_min_output_size(510));

    assert_eq!(usize::MAX, cobsr::encode_min_output_size(usize::MAX));
    assert_eq!(
        usize::MAX - 1,
        cobsr::encode_min_output_size(usize::MAX - 1)
    );
}

#[test]
fn test_cobsr_encode_max_output_size() {
    assert_eq!(1, cobsr::encode_max_output_size(0));
    assert_eq!(2, cobsr::encode_max_output_size(1));
    assert_eq!(3, cobsr::encode_max_output_size(2));

    assert_eq!(254, cobsr::encode_max_output_size(253));
    assert_eq!(255, cobsr::encode_max_output_size(254));
    assert_eq!(257, cobsr::encode_max_output_size(255));
    assert_eq!(258, cobsr::encode_max_output_size(256));

    assert_eq!(509, cobsr::encode_max_output_size(507));
    assert_eq!(510, cobsr::encode_max_output_size(508));
    assert_eq!(512, cobsr::encode_max_output_size(509));
    assert_eq!(513, cobsr::encode_max_output_size(510));

    assert_eq!(usize::MAX, cobsr::encode_max_output_size(usize::MAX));
    let increase = usize::MAX / 255;
    assert_eq!(
        usize::MAX,
        cobsr::encode_max_output_size(usize::MAX - increase)
    );
}

#[test]
fn test_cobsr_decode_min_output_size() {
    assert_eq!(0, cobsr::decode_min_output_size(0));
    assert_eq!(0, cobsr::decode_min_output_size(1));
    assert_eq!(1, cobsr::decode_min_output_size(2));
    assert_eq!(2, cobsr::decode_min_output_size(3));

    assert_eq!(253, cobsr::decode_min_output_size(254));
    assert_eq!(254, cobsr::decode_min_output_size(255));
    assert_eq!(254, cobsr::decode_min_output_size(256));
    assert_eq!(255, cobsr::decode_min_output_size(257));

    assert_eq!(507, cobsr::decode_min_output_size(509));
    assert_eq!(508, cobsr::decode_min_output_size(510));
    assert_eq!(508, cobsr::decode_min_output_size(511));
    assert_eq!(509, cobsr::decode_min_output_size(512));

    assert_eq!(
        usize::MAX - (usize::MAX - 2) / 255 - 2,
        cobsr::decode_min_output_size(usize::MAX - 1)
    );
    assert_eq!(
        usize::MAX - (usize::MAX - 1) / 255 - 1,
        cobsr::decode_min_output_size(usize::MAX)
    );
}

#[test]
fn test_cobsr_decode_max_output_size() {
    assert_eq!(0, cobsr::decode_max_output_size(0));
    assert_eq!(1, cobsr::decode_max_output_size(1));
    assert_eq!(2, cobsr::decode_max_output_size(2));
    assert_eq!(3, cobsr::decode_max_output_size(3));

    assert_eq!(
        usize::MAX - 1,
        cobsr::decode_max_output_size(usize::MAX - 1)
    );
    assert_eq!(usize::MAX, cobsr::decode_max_output_size(usize::MAX));
}

#[test]
fn test_cobsr_array_predefined() {
    for mapping in PREDEFINED_ENCODINGS.iter() {
        let mut encode_out_vec = vec![0_u8; cobsr::encode_max_output_size(mapping.rawdata.len())];
        let enc_result = cobsr::encode_array(&mut encode_out_vec[..], mapping.rawdata);
        assert!(enc_result.is_ok());
        assert_eq!(
            enc_result.clone().unwrap(),
            mapping.encoded,
            "{}",
            mapping.description
        );

        let mut decode_out_vec =
            vec![0_u8; cobsr::decode_max_output_size(enc_result.clone().unwrap().len())];
        let dec_result = cobsr::decode_array(&mut decode_out_vec[..], &enc_result.unwrap());
        assert!(dec_result.is_ok());
        assert_eq!(
            dec_result.unwrap(),
            mapping.rawdata,
            "{}",
            mapping.description
        );
    }
}

#[test]
fn test_cobsr_encode_to_slice_predefined() {
    for mapping in PREDEFINED_ENCODINGS.iter() {
        // Exactly-sized buffer should succeed, and be completely used.
        let mut encode_out_vec = vec![0xCC_u8; mapping.encoded.len()];
        let mut out: &mut [u8] = &mut encode_out_vec[..];
        assert_eq!(
            cobsr::encode_to(&mut out, mapping.rawdata),
            Ok(mapping.encoded.len()),
            "{}",
            mapping.description
        );
        assert_eq!(out.len(), 0, "{}", mapping.description);
        assert_eq!(encode_out_vec, mapping.encoded, "{}", mapping.description);

        // Max-sized buffer should succeed, with the slice advanced past the output.
        let buf_len = cobsr::encode_max_output_size(mapping.rawdata.len());
        let mut encode_out_vec = vec![0xCC_u8; buf_len];
        let mut out: &mut [u8] = &mut encode_out_vec[..];
        assert_eq!(
            cobsr::encode_to(&mut out, mapping.rawdata),
            Ok(mapping.encoded.len()),
            "{}",
            mapping.description
        );
        let used_len = buf_len - out.len();
        assert_eq!(
            &encode_out_vec[..used_len],
            mapping.encoded,
            "{}",
            mapping.description
        );

        // One byte too small should fail.
        let mut encode_out_vec = vec![0xCC_u8; mapping.encoded.len() - 1];
        let mut out: &mut [u8] = &mut encode_out_vec[..];
        assert_eq!(
            cobsr::encode_to(&mut out, mapping.rawdata),
            Err(::cobs2::Error::OutputBufferTooSmall),
            "{}",
            mapping.description
        );
    }
}

#[test]
fn test_cobsr_encode_to_slice_appends() {
    // Successive encodes into one buffer are placed one after the other.
    let mut buf = [0xCC_u8; 20];
    let mut out: &mut [u8] = &mut buf;
    assert_eq!(cobsr::encode_to(&mut out, b"AB\0C"), Ok(4));
    assert_eq!(cobsr::encode_to(&mut out, b"\x01"), Ok(2));
    let used_len = 20 - out.len();
    assert_eq!(&buf[..used_len], b"\x03ABC\x02\x01");
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_encode_to_vector_predefined() {
    for mapping in PREDEFINED_ENCODINGS.iter() {
        // Output is appended to any existing vector content.
        let mut encode_out_vec = b"prefix".to_vec();
        assert_eq!(
            cobsr::encode_to(&mut encode_out_vec, mapping.rawdata),
            Ok(mapping.encoded.len()),
            "{}",
            mapping.description
        );
        assert_eq!(&encode_out_vec[..6], b"prefix", "{}", mapping.description);
        assert_eq!(
            &encode_out_vec[6..],
            mapping.encoded,
            "{}",
            mapping.description
        );
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_encode_to_matches_iter() {
    // Compare against the independent iterator encoder implementation, for many lengths and
    // densities of zero-bytes, covering block-boundary cases around multiples of 254, and both
    // low and high final byte values.
    let mut seed: u32 = 1;
    let mut rnd = || {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        (seed >> 16) as u8
    };
    for len in 0..1200_usize {
        for zero_1_in in [0_u8, 1, 2, 8, 128, 255] {
            for last_byte in [None, Some(1_u8), Some(2), Some(0xFE), Some(0xFF)] {
                let mut data: Vec<u8> = (0..len)
                    .map(|_| {
                        let r = rnd();
                        if zero_1_in != 0 && r % zero_1_in == 0 {
                            0
                        } else {
                            r.max(1)
                        }
                    })
                    .collect();
                if let (Some(b), Some(last)) = (last_byte, data.last_mut()) {
                    *last = b;
                }
                let expected: Vec<u8> = cobsr::encode_iter(data.iter().copied()).collect();

                let mut encode_out_vec = Vec::new();
                assert_eq!(
                    cobsr::encode_to(&mut encode_out_vec, &data),
                    Ok(expected.len())
                );
                assert_eq!(
                    encode_out_vec, expected,
                    "len {} zero_1_in {} last {:?}",
                    len, zero_1_in, last_byte
                );

                let mut buf = vec![0xCC_u8; expected.len()];
                assert_eq!(cobsr::encode_array(&mut buf, &data).unwrap(), &expected[..]);
                let mut buf = vec![0xCC_u8; expected.len() - 1];
                assert_eq!(
                    cobsr::encode_array(&mut buf, &data),
                    Err(::cobs2::Error::OutputBufferTooSmall)
                );

                assert_eq!(cobsr::decode_vector(&expected).unwrap(), data);
            }
        }
    }
}

#[test]
fn test_cobsr_decode_array_predefined() {
    for mapping in PREDEFINED_DECODINGS.iter() {
        let mut decode_out_vec = vec![0_u8; cobsr::decode_max_output_size(mapping.encoded.len())];
        let dec_result = cobsr::decode_array(&mut decode_out_vec[..], mapping.encoded);
        assert!(dec_result.is_ok());
        assert_eq!(
            dec_result.unwrap(),
            mapping.rawdata,
            "{}",
            mapping.description
        );
    }
}

#[test]
fn test_cobsr_encode_array_buffer_too_small() {
    {
        let in_data = b"\x01\x01\x01\x01\x01";
        let mut cobsr_encode_buf = [0xCC_u8; 5];
        let result = cobsr::encode_array(&mut cobsr_encode_buf, in_data);
        assert_eq!(result, Err(::cobs2::Error::OutputBufferTooSmall));
    }

    {
        let in_data = b"\x01\x01\x01\x01\x01";
        let mut cobsr_encode_buf = [0xCC_u8; 6];
        let result = cobsr::encode_array(&mut cobsr_encode_buf, in_data);
        assert_ne!(result, Err(::cobs2::Error::OutputBufferTooSmall));
    }

    {
        let in_data = b"\x00\x00\x00\x00\x00";
        let mut cobsr_encode_buf = [0xCC_u8; 5];
        let result = cobsr::encode_array(&mut cobsr_encode_buf, in_data);
        assert_eq!(result, Err(::cobs2::Error::OutputBufferTooSmall));
    }

    {
        let in_data = b"\x00\x00\x00\x00\x00";
        let mut cobsr_encode_buf = [0xCC_u8; 6];
        let result = cobsr::encode_array(&mut cobsr_encode_buf, in_data);
        assert_ne!(result, Err(::cobs2::Error::OutputBufferTooSmall));
    }
}

#[test]
fn test_cobsr_decode_to_slice_predefined() {
    let encodings = PREDEFINED_ENCODINGS
        .iter()
        .chain(PREDEFINED_DECODINGS.iter());
    for mapping in encodings {
        // Exactly-sized buffer should succeed, and be completely used.
        let mut decode_out_vec = vec![0xCC_u8; mapping.rawdata.len()];
        let mut out: &mut [u8] = &mut decode_out_vec[..];
        assert_eq!(
            cobsr::decode_to(&mut out, mapping.encoded),
            Ok(mapping.rawdata.len()),
            "{}",
            mapping.description
        );
        assert_eq!(out.len(), 0, "{}", mapping.description);
        assert_eq!(decode_out_vec, mapping.rawdata, "{}", mapping.description);

        // Max-sized buffer should succeed, with the slice advanced past the output.
        let buf_len = cobsr::decode_max_output_size(mapping.encoded.len());
        let mut decode_out_vec = vec![0xCC_u8; buf_len];
        let mut out: &mut [u8] = &mut decode_out_vec[..];
        assert_eq!(
            cobsr::decode_to(&mut out, mapping.encoded),
            Ok(mapping.rawdata.len()),
            "{}",
            mapping.description
        );
        let used_len = buf_len - out.len();
        assert_eq!(
            &decode_out_vec[..used_len],
            mapping.rawdata,
            "{}",
            mapping.description
        );

        // One byte too small should fail.
        if !mapping.rawdata.is_empty() {
            let mut decode_out_vec = vec![0xCC_u8; mapping.rawdata.len() - 1];
            let mut out: &mut [u8] = &mut decode_out_vec[..];
            assert_eq!(
                cobsr::decode_to(&mut out, mapping.encoded),
                Err(::cobs2::Error::OutputBufferTooSmall),
                "{}",
                mapping.description
            );
        }
    }
}

#[test]
fn test_cobsr_decode_to_slice_appends() {
    // Successive decodes into one buffer are placed one after the other.
    let mut buf = [0xCC_u8; 20];
    let mut out: &mut [u8] = &mut buf;
    assert_eq!(cobsr::decode_to(&mut out, b"\x03AB\x01\x01"), Ok(4));
    assert_eq!(cobsr::decode_to(&mut out, b"\x02C"), Ok(1));
    let used_len = 20 - out.len();
    assert_eq!(&buf[..used_len], b"AB\0\0C");
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_decode_to_vector_predefined() {
    let encodings = PREDEFINED_ENCODINGS
        .iter()
        .chain(PREDEFINED_DECODINGS.iter());
    for mapping in encodings {
        // Output is appended to any existing vector content.
        let mut decode_out_vec = b"prefix".to_vec();
        assert_eq!(
            cobsr::decode_to(&mut decode_out_vec, mapping.encoded),
            Ok(mapping.rawdata.len()),
            "{}",
            mapping.description
        );
        assert_eq!(&decode_out_vec[..6], b"prefix", "{}", mapping.description);
        assert_eq!(
            &decode_out_vec[6..],
            mapping.rawdata,
            "{}",
            mapping.description
        );
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_decode_to_bad() {
    let bad_encodings = [
        (&b"\x00sAAA"[..], ::cobs2::Error::ZeroInEncodedData),
        (&b"\x05\x00AAA"[..], ::cobs2::Error::ZeroInEncodedData),
        (&b"\x03AB\x02\x00"[..], ::cobs2::Error::ZeroInEncodedData),
    ];
    for (bad_data, expected_err) in bad_encodings.iter() {
        let mut decode_out_vec = Vec::new();
        assert_eq!(
            cobsr::decode_to(&mut decode_out_vec, bad_data),
            Err(expected_err.clone()),
            "{:02X?}",
            bad_data
        );
    }
}

#[test]
fn test_cobsr_decode_to_input_error_precedence() {
    // Each block is checked before any of it is written, so an invalid block is reported as
    // such, even if the output buffer would also be too small for it.
    let mut buf = [0xCC_u8; 1];
    let mut out: &mut [u8] = &mut buf;
    assert_eq!(
        cobsr::decode_to(&mut out, b"\x05AA\x00A"),
        Err(::cobs2::Error::ZeroInEncodedData)
    );
    let mut out: &mut [u8] = &mut buf;
    assert_eq!(
        cobsr::decode_to(&mut out, b"\x7FAA\x00"),
        Err(::cobs2::Error::ZeroInEncodedData)
    );
}

#[test]
fn test_cobsr_decode_array_buffer_too_small() {
    {
        let cobsr_encoded_data = b"\x05AAAA";
        let mut cobsr_decode_buf = [0xCC_u8; 3];
        let result = cobsr::decode_array(&mut cobsr_decode_buf, cobsr_encoded_data);
        assert_eq!(result, Err(::cobs2::Error::OutputBufferTooSmall));
    }

    {
        let cobsr_encoded_data = b"\x05AAAA";
        let mut cobsr_decode_buf = [0xCC_u8; 5];
        let result = cobsr::decode_array(&mut cobsr_decode_buf, cobsr_encoded_data);
        assert_ne!(result, Err(::cobs2::Error::OutputBufferTooSmall));
    }
}

#[test]
fn test_cobsr_decode_array_bad() {
    // Try decoding bad data.
    let mut cobsr_decode_buf = [0xCC_u8; 50];

    {
        let bad_cobsr_encoded_data = b"\x00sAAA";
        let result = cobsr::decode_array(&mut cobsr_decode_buf, bad_cobsr_encoded_data);
        assert_eq!(result, Err(::cobs2::Error::ZeroInEncodedData));
    }

    {
        let bad_cobsr_encoded_data = b"\x05\x00AAA";
        let result = cobsr::decode_array(&mut cobsr_decode_buf, bad_cobsr_encoded_data);
        assert_eq!(result, Err(::cobs2::Error::ZeroInEncodedData));
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_vector_predefined() {
    for mapping in PREDEFINED_ENCODINGS.iter() {
        let enc_result = cobsr::encode_vector(mapping.rawdata);
        assert!(enc_result.is_ok());
        assert_eq!(
            enc_result.clone().unwrap(),
            mapping.encoded,
            "{}",
            mapping.description
        );

        let dec_result = cobsr::decode_vector(&enc_result.unwrap());
        assert!(dec_result.is_ok());
        assert_eq!(
            dec_result.unwrap(),
            mapping.rawdata,
            "{}",
            mapping.description
        );
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_decode_vector_predefined() {
    for mapping in PREDEFINED_DECODINGS.iter() {
        let dec_result = cobsr::decode_vector(mapping.encoded);
        assert!(dec_result.is_ok());
        assert_eq!(
            dec_result.unwrap(),
            mapping.rawdata,
            "{}",
            mapping.description
        );
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_decode_vector_bad() {
    // Try decoding bad data.
    let bad_cobs_encoded_data = b"\x00sAAA";
    let result = cobsr::decode_vector(bad_cobs_encoded_data);
    assert_eq!(result, Err(::cobs2::Error::ZeroInEncodedData));

    let bad_cobs_encoded_data = b"\x05\x00AAA";
    let result = cobsr::decode_vector(bad_cobs_encoded_data);
    assert_eq!(result, Err(::cobs2::Error::ZeroInEncodedData));
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_iter_predefined() {
    for mapping in PREDEFINED_ENCODINGS.iter() {
        let encode_in_vec = mapping.rawdata.to_vec();
        let encode_out_vec: Vec<u8> = cobsr::encode_iter(encode_in_vec.into_iter()).collect();
        assert_eq!(encode_out_vec, mapping.encoded, "{}", mapping.description);

        let decode_out_vec: Vec<u8> = cobsr::decode_iter(encode_out_vec.into_iter()).collect();
        assert_eq!(decode_out_vec, mapping.rawdata, "{}", mapping.description);
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_ref_iter_predefined() {
    for mapping in PREDEFINED_ENCODINGS.iter() {
        let encode_in_vec = mapping.rawdata.to_vec();
        let encode_out_vec: Vec<u8> = cobsr::encode_ref_iter(encode_in_vec.iter()).collect();
        assert_eq!(encode_out_vec, mapping.encoded, "{}", mapping.description);

        let decode_out_vec: Vec<u8> = cobsr::decode_ref_iter(encode_out_vec.iter()).collect();
        assert_eq!(decode_out_vec, mapping.rawdata, "{}", mapping.description);
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_decode_iter_predefined() {
    for mapping in PREDEFINED_DECODINGS.iter() {
        let decode_in_vec = mapping.encoded.to_vec();
        let decode_out_vec: Vec<u8> = cobsr::decode_iter(decode_in_vec.into_iter()).collect();
        assert_eq!(decode_out_vec, mapping.rawdata, "{}", mapping.description);
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_decode_ref_iter_predefined() {
    for mapping in PREDEFINED_DECODINGS.iter() {
        let decode_in_vec = mapping.encoded.to_vec();
        let decode_out_vec: Vec<u8> = cobsr::decode_ref_iter(decode_in_vec.iter()).collect();
        assert_eq!(decode_out_vec, mapping.rawdata, "{}", mapping.description);
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_decode_result_iter_predefined() {
    for mapping in PREDEFINED_ENCODINGS
        .iter()
        .chain(PREDEFINED_DECODINGS.iter())
    {
        let decode_in_vec = mapping.encoded.to_vec();
        let decode_out_result_vec: Result<Vec<u8>> =
            cobsr::decode_result_iter(decode_in_vec.into_iter()).collect();
        assert!(decode_out_result_vec.is_ok(), "{}", mapping.description);
        assert_eq!(
            decode_out_result_vec.unwrap_or_default(),
            mapping.rawdata,
            "{}",
            mapping.description
        );
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_decode_result_ref_iter_predefined() {
    for mapping in PREDEFINED_ENCODINGS
        .iter()
        .chain(PREDEFINED_DECODINGS.iter())
    {
        let decode_in_vec = mapping.encoded.to_vec();
        let decode_out_result_vec: Result<Vec<u8>> =
            cobsr::decode_result_ref_iter(decode_in_vec.iter()).collect();
        assert!(decode_out_result_vec.is_ok(), "{}", mapping.description);
        assert_eq!(
            decode_out_result_vec.unwrap_or_default(),
            mapping.rawdata,
            "{}",
            mapping.description
        );
    }
}

#[test]
fn test_cobsr_decode_result_iter_bad() {
    // Try decoding bad data.
    let bad_cobsr_encoded_data = b"\x00sAAA".to_vec();
    let result: Result<Vec<u8>> =
        cobsr::decode_result_iter(bad_cobsr_encoded_data.into_iter()).collect();
    assert_eq!(result, Err(::cobs2::Error::ZeroInEncodedData));

    let bad_cobsr_encoded_data = b"\x05\x00AAA".to_vec();
    let result: Result<Vec<u8>> =
        cobsr::decode_result_iter(bad_cobsr_encoded_data.into_iter()).collect();
    assert_eq!(result, Err(::cobs2::Error::ZeroInEncodedData));
}

#[test]
fn test_cobsr_decode_result_ref_iter_bad() {
    // Try decoding bad data.
    let bad_cobsr_encoded_data = b"\x00sAAA".to_vec();
    let result: Result<Vec<u8>> =
        cobsr::decode_result_ref_iter(bad_cobsr_encoded_data.iter()).collect();
    assert_eq!(result, Err(::cobs2::Error::ZeroInEncodedData));

    let bad_cobsr_encoded_data = b"\x05\x00AAA".to_vec();
    let result: Result<Vec<u8>> =
        cobsr::decode_result_ref_iter(bad_cobsr_encoded_data.iter()).collect();
    assert_eq!(result, Err(::cobs2::Error::ZeroInEncodedData));
}

#[test]
/// Show how the iterator API can be used with other containers. Eg [Bytes].
fn test_cobsr_iter_predefined_w_bytes() {
    for mapping in PREDEFINED_ENCODINGS.iter() {
        let encode_in_bytes = Bytes::from(mapping.rawdata);
        let encode_out_bytes: Bytes = cobsr::encode_iter(encode_in_bytes.into_iter()).collect();
        assert_eq!(encode_out_bytes, mapping.encoded, "{}", mapping.description);

        let decode_out_bytes: Bytes = cobsr::decode_iter(encode_out_bytes.into_iter()).collect();
        assert_eq!(decode_out_bytes, mapping.rawdata, "{}", mapping.description);
    }
}

#[test]
/// Show how the ref iterator API can be used with other containers. Eg [Bytes].
fn test_cobsr_ref_iter_predefined_w_bytes() {
    for mapping in PREDEFINED_ENCODINGS.iter() {
        let encode_in_bytes = Bytes::from(mapping.rawdata);
        let encode_out_bytes: Bytes = cobsr::encode_ref_iter(encode_in_bytes.iter()).collect();
        assert_eq!(encode_out_bytes, mapping.encoded, "{}", mapping.description);

        let decode_out_bytes: Bytes = cobsr::decode_ref_iter(encode_out_bytes.iter()).collect();
        assert_eq!(decode_out_bytes, mapping.rawdata, "{}", mapping.description);
    }
}

/// Simple deterministic pseudo-random byte generator, for repeatable tests.
struct TestRng(u32);

impl TestRng {
    fn next_u8(&mut self) -> u8 {
        self.0 = self.0.wrapping_mul(1103515245).wrapping_add(12345);
        (self.0 >> 16) as u8
    }

    /// Random data of the given length. `zero_1_in` sets the density of zero bytes (0 for none).
    fn data(&mut self, len: usize, zero_1_in: u8) -> Vec<u8> {
        (0..len)
            .map(|_| {
                let r = self.next_u8();
                if zero_1_in != 0 && r % zero_1_in == 0 {
                    0
                } else {
                    r.max(1)
                }
            })
            .collect()
    }
}

/// Test lengths covering block boundaries (multiples of 254) up to several blocks.
fn test_lengths() -> impl Iterator<Item = usize> {
    (0..600_usize).chain(
        [761, 762, 763, 1015, 1016, 1017, 2000, 2539, 2540, 2541]
            .iter()
            .copied(),
    )
}

fn assert_size_hint(hint: (usize, Option<usize>), actual: usize, what: &str) {
    assert!(
        hint.0 <= actual,
        "{}: size_hint {:?}, actual {}",
        what,
        hint,
        actual
    );
    if let Some(upper) = hint.1 {
        assert!(
            actual <= upper,
            "{}: size_hint {:?}, actual {}",
            what,
            hint,
            actual
        );
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_round_trip_all_apis() {
    // Every encoder must give the same output, and every decoder must recover the original,
    // across many lengths (including multi-block) and densities of zero-bytes.
    let mut rng = TestRng(11);
    for len in test_lengths() {
        for zero_1_in in [0_u8, 1, 2, 8, 255] {
            let data = rng.data(len, zero_1_in);
            let what = format!("len {} zero_1_in {}", len, zero_1_in);

            let encoded = cobsr::encode_vector(&data).unwrap();
            let mut buf = vec![0xCC_u8; cobsr::encode_max_output_size(len)];
            assert_eq!(
                cobsr::encode_array(&mut buf, &data).unwrap(),
                &encoded[..],
                "{}",
                what
            );
            let mut encode_to_vec = Vec::new();
            assert_eq!(
                cobsr::encode_to(&mut encode_to_vec, &data),
                Ok(encoded.len()),
                "{}",
                what
            );
            assert_eq!(encode_to_vec, encoded, "{}", what);
            assert_eq!(
                cobsr::encode_iter(data.iter().copied()).collect::<Vec<u8>>(),
                encoded,
                "{}",
                what
            );
            assert_eq!(
                cobsr::encode_ref_iter(data.iter()).collect::<Vec<u8>>(),
                encoded,
                "{}",
                what
            );
            assert!(!encoded.contains(&0), "{}", what);

            assert_eq!(cobsr::decode_vector(&encoded).unwrap(), data, "{}", what);
            let mut buf = vec![0xCC_u8; cobsr::decode_max_output_size(encoded.len())];
            assert_eq!(
                cobsr::decode_array(&mut buf, &encoded).unwrap(),
                &data[..],
                "{}",
                what
            );
            let mut decode_to_vec = Vec::new();
            assert_eq!(
                cobsr::decode_to(&mut decode_to_vec, &encoded),
                Ok(data.len()),
                "{}",
                what
            );
            assert_eq!(decode_to_vec, data, "{}", what);
            assert_eq!(
                cobsr::decode_iter(encoded.iter().copied()).collect::<Vec<u8>>(),
                data,
                "{}",
                what
            );
            assert_eq!(
                cobsr::decode_ref_iter(encoded.iter()).collect::<Vec<u8>>(),
                data,
                "{}",
                what
            );
            assert_eq!(
                cobsr::decode_result_iter(encoded.iter().copied())
                    .collect::<Result<Vec<u8>>>()
                    .unwrap(),
                data,
                "{}",
                what
            );
            assert_eq!(
                cobsr::decode_result_ref_iter(encoded.iter())
                    .collect::<Result<Vec<u8>>>()
                    .unwrap(),
                data,
                "{}",
                what
            );
        }
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_output_size_bounds() {
    // Actual encoded and decoded sizes must be within the min/max output size functions' bounds.
    let mut rng = TestRng(12);
    for len in test_lengths() {
        for zero_1_in in [0_u8, 1, 3, 50] {
            let data = rng.data(len, zero_1_in);
            let encoded = cobsr::encode_vector(&data).unwrap();
            let what = format!(
                "len {} zero_1_in {} encoded len {}",
                len,
                zero_1_in,
                encoded.len()
            );
            assert!(
                cobsr::encode_min_output_size(len) <= encoded.len(),
                "{}",
                what
            );
            assert!(
                encoded.len() <= cobsr::encode_max_output_size(len),
                "{}",
                what
            );
            assert!(
                cobsr::decode_min_output_size(encoded.len()) <= len,
                "{}",
                what
            );
            assert!(
                len <= cobsr::decode_max_output_size(encoded.len()),
                "{}",
                what
            );
        }
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_iter_size_hint() {
    // Every iterator's size_hint() must bound the number of items it actually produces, at
    // every point through the iteration.
    let mut rng = TestRng(13);
    for len in test_lengths().step_by(7) {
        for zero_1_in in [0_u8, 1, 8] {
            let data = rng.data(len, zero_1_in);
            let encoded = cobsr::encode_vector(&data).unwrap();
            let what = format!("len {} zero_1_in {}", len, zero_1_in);

            macro_rules! check {
                ($name:expr, $make_iter:expr) => {{
                    let total = $make_iter.count();
                    let mut it = $make_iter;
                    for consumed in 0..=total {
                        let hint = it.size_hint();
                        assert_size_hint(
                            hint,
                            total - consumed,
                            &format!("{} after {} {}", $name, consumed, what),
                        );
                        it.next();
                    }
                }};
            }
            check!("encode_iter", cobsr::encode_iter(data.iter().copied()));
            check!("encode_ref_iter", cobsr::encode_ref_iter(data.iter()));
            check!("decode_iter", cobsr::decode_iter(encoded.iter().copied()));
            check!("decode_ref_iter", cobsr::decode_ref_iter(encoded.iter()));
            check!(
                "decode_result_iter",
                cobsr::decode_result_iter(encoded.iter().copied())
            );
            check!(
                "decode_result_ref_iter",
                cobsr::decode_result_ref_iter(encoded.iter())
            );
        }
    }
}

#[test]
fn test_cobsr_iter_after_end() {
    // Once input is exhausted, iterators keep returning None.
    for mapping in PREDEFINED_ENCODINGS.iter() {
        let mut it = cobsr::encode_iter(mapping.rawdata.iter().copied());
        assert_eq!(
            it.by_ref().count(),
            mapping.encoded.len(),
            "{}",
            mapping.description
        );
        for _ in 0..3 {
            assert_eq!(it.next(), None, "encode_iter {}", mapping.description);
        }

        let mut it = cobsr::decode_iter(mapping.encoded.iter().copied());
        assert_eq!(
            it.by_ref().count(),
            mapping.rawdata.len(),
            "{}",
            mapping.description
        );
        for _ in 0..3 {
            assert_eq!(it.next(), None, "decode_iter {}", mapping.description);
        }

        let mut it = cobsr::decode_ref_iter(mapping.encoded.iter());
        assert_eq!(
            it.by_ref().count(),
            mapping.rawdata.len(),
            "{}",
            mapping.description
        );
        for _ in 0..3 {
            assert_eq!(it.next(), None, "decode_ref_iter {}", mapping.description);
        }

        let mut it = cobsr::decode_result_iter(mapping.encoded.iter().copied());
        assert_eq!(
            it.by_ref().count(),
            mapping.rawdata.len(),
            "{}",
            mapping.description
        );
        for _ in 0..3 {
            assert_eq!(
                it.next(),
                None,
                "decode_result_iter {}",
                mapping.description
            );
        }
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_decode_iter_zero_delimited_stream() {
    // decode_iter() can decode a stream of zero-delimited packets, one packet at a time.
    let packets: Vec<&[u8]> = PREDEFINED_ENCODINGS.iter().map(|m| m.rawdata).collect();
    let mut stream = Vec::new();
    for packet in packets.iter() {
        stream.extend(cobsr::encode_vector(packet).unwrap());
        stream.push(0);
    }

    let mut it = cobsr::decode_iter(stream.iter().copied());
    for (i, packet) in packets.iter().enumerate() {
        let decoded: Vec<u8> = it.by_ref().collect();
        assert_eq!(
            &decoded[..],
            *packet,
            "packet {}: {}",
            i,
            PREDEFINED_ENCODINGS[i].description
        );
    }
    assert_eq!(it.next(), None);

    let mut it = cobsr::decode_ref_iter(stream.iter());
    for (i, packet) in packets.iter().enumerate() {
        let decoded: Vec<u8> = it.by_ref().collect();
        assert_eq!(
            &decoded[..],
            *packet,
            "packet {}: {}",
            i,
            PREDEFINED_ENCODINGS[i].description
        );
    }
    assert_eq!(it.next(), None);
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_decode_iter_bad_best_effort() {
    // decode_iter() doesn't report errors, but decodes as far as it can.
    let cases: [(&[u8], &[u8]); 3] = [
        (b"\x03AB\x00\x02C", b"AB"), // Zero in middle: regarded as end of data.
        (b"\x00\x02C", b""),         // Leading zero: regarded as end of data.
        (b"\x05A\x00B", b"A\x05"),   // Zero within a block: final length code is output.
    ];
    for (encoded, expected) in cases.iter() {
        let decoded: Vec<u8> = cobsr::decode_iter(encoded.iter().copied()).collect();
        assert_eq!(&decoded[..], *expected, "{:02X?}", encoded);
        let decoded: Vec<u8> = cobsr::decode_ref_iter(encoded.iter()).collect();
        assert_eq!(&decoded[..], *expected, "{:02X?}", encoded);
    }
}

#[cfg(feature = "alloc")]
#[test]
fn test_cobsr_encodings_rejected_by_cobs_decoders() {
    // Where COBS/R moves the final data byte into the length code, the result is not valid
    // COBS. The COBS decoders must report it as truncated, not silently decode it.
    use ::cobs2::cobs;
    for mapping in PREDEFINED_ENCODINGS.iter() {
        let cobs_encoded = cobs::encode_vector(mapping.rawdata).unwrap();
        if cobs_encoded == mapping.encoded {
            continue; // Same in COBS and COBS/R.
        }
        let err = ::cobs2::Error::TruncatedEncodedData;
        assert_eq!(
            cobs::decode_vector(mapping.encoded),
            Err(err.clone()),
            "{}",
            mapping.description
        );
        let mut decode_to_vec = Vec::new();
        assert_eq!(
            cobs::decode_to(&mut decode_to_vec, mapping.encoded),
            Err(err.clone()),
            "{}",
            mapping.description
        );
        let result: Result<Vec<u8>> =
            cobs::decode_result_iter(mapping.encoded.iter().copied()).collect();
        assert_eq!(result, Err(err), "{}", mapping.description);
    }
}
