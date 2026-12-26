// icu_decimal 2, icu_locale 2, fixed_decimal 0.7
use fixed_decimal::Decimal;
use icu_decimal::DecimalFormatter;
use icu_locale::locale;
use std::{fs, time::Instant};

pub fn bench(name: &str) -> (u128, usize) {
    let formatter = DecimalFormatter::try_new(locale!("en-US").into(), Default::default()).unwrap();
    let data = fs::read("unicode").unwrap();
    let text = fs::read_to_string("unicode").unwrap();
    let mut total = 0;
    let start = Instant::now();
    match name {
        "encode" => {
            for i in 0..1000 {
                let bytes = text.as_bytes().to_vec();
                assert_eq!(bytes.len(), data.len());
                assert_eq!(bytes[i], data[i]);
                total += bytes.len();
            }
        }
        "decode" => {
            for _ in 0..1000 {
                assert_eq!(std::str::from_utf8(&data).unwrap().to_owned(), text);
                total += 1;
            }
        }
        "intl" => {
            for i in 0..20000 {
                let mut decimal = Decimal::from(i * 100 + 25);
                decimal.multiply_pow10(-2);
                let value = formatter.format(&decimal).to_string();
                if i == 1234 {
                    assert_eq!(value, "1,234.25");
                }
                total += value.len();
            }
        }
        _ => panic!("unknown web case"),
    }
    (start.elapsed().as_nanos(), total)
}
