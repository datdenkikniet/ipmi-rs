macro_rules! netfn {
    ($($name:ident => [$req:literal | $resp:literal]),*) => {
        #[cfg_attr(feature = "defmt", derive(defmt::Format))]
        #[derive(Debug, Clone, Copy, PartialEq)]
        #[allow(missing_docs)]
        pub enum NetFn {
            $($name,)*
            /// A reserved netfn.
            Reserved(u8),
        }

        impl From<u8> for NetFn {
            fn from(value: u8) -> Self {
                Self::from_value(value)
            }
        }

        impl NetFn {
            /// Parse a `NetFn` from its raw wire value.
            pub const fn from_value(value: u8) -> Self {
                match value {
                    $($req | $resp => Self::$name,)*
                    v => Self::Reserved(v),
                }
            }

            /// Get the raw data for the request value of this netfn.
            pub const fn request_value(&self) -> u8 {
                match self {
                    $(Self::$name => $req,)*
                    Self::Reserved(v) => {
                        if *v % 2 == 1 {
                            *v - 1
                        } else {
                            *v
                        }
                    }
                }
            }

            /// Get the raw data for the response value of this netfn.
            pub const fn response_value(&self) -> u8 {
                match self {
                    $(Self::$name => $resp,)*
                    NetFn::Reserved(v) => {
                        if *v % 2 == 0 {
                            *v + 1
                        } else {
                            *v
                        }
                    }
                }
            }
        }
    };
}

netfn!(
    Chassis => [0x00 | 0x01],
    Bridge => [0x02 | 0x03],
    SensorEvent => [0x04 | 0x05],
    App => [0x06 | 0x07],
    Firmware => [0x08 | 0x09],
    Storage => [0x0A | 0x0B],
    Transport => [0x0C | 0x0D],
    GroupExtension => [0x2C | 0x2D],
    OemGroup => [0x2E | 0x2F]
);

impl NetFn {
    /// Check whether `v` is a response value.
    pub const fn is_response_value(v: u8) -> bool {
        v % 2 == 1
    }

    /// Check whether `v` is a request value.
    pub const fn is_request_value(v: u8) -> bool {
        !Self::is_response_value(v)
    }
}

#[test]
fn even_is_request() {
    for v in 0..u8::MAX / 2 {
        assert!(NetFn::is_request_value(v * 2));
    }
}

#[test]
fn uneven_is_response() {
    for v in 0..u8::MAX / 2 {
        assert!(NetFn::is_response_value(v * 2 + 1));
    }
}
