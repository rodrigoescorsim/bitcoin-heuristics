pub fn encode_btc_price(price_usd: Option<f64>) -> u8 {
    let price_usd = match price_usd {
        Some(p) => p,
        None => return 0,
    };
    if price_usd < 1.0 {
        return 0;
    }

    if price_usd <= 100.0 {
        return 1 + ((price_usd / 20.0) as u8).min(4);
    }

    if price_usd <= 1000.0 {
        return 6 + (((price_usd - 100.0) / 180.0) as u8).min(4);
    }

    if price_usd <= 10000.0 {
        return 11 + (((price_usd - 1000.0) / 600.0) as u8).min(14);
    }

    if price_usd <= 50000.0 {
        return 26 + (((price_usd - 10000.0) / 2666.0) as u8).min(14);
    }

    if price_usd <= 150000.0 {
        return 41 + (((price_usd - 50000.0) / 6666.0) as u8).min(14);
    }

    if price_usd <= 500000.0 {
        return 56 + (((price_usd - 150000.0) / 50000.0) as u8).min(6);
    }

    63
}
