use crate::map::objects::item_library::Coin;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LootScore {
    pub value_in_squires: u32
}

struct CurrencyTotal {
    regents: u32,
    barons: u32,
    squires: u32
}

impl LootScore {

    fn determine_currency_total(&self) -> CurrencyTotal {
        let regent_score : u32 =  self.value_in_squires / 240;
        // What's left over after counting up the regents
        let regent_remainder =  self.value_in_squires % 240;

        // What's left over in barons after counting up the barons
        let baron_score : u32 = regent_remainder / 12;
        let baron_remainder = regent_remainder % 12;

        // Whatevers left after the barons is in squires
        let squire_score : u32 = baron_remainder;

        CurrencyTotal {
            regents: regent_score,
            barons: baron_score,
            squires: squire_score
        }
    }

    /// Describes the total score for all major currency units including zeros i.e "0R 1b 2s"
    pub fn describe_formally(&self) -> String {
        let total = self.determine_currency_total();
        format!(
            "{}{} {}{} {}{}",
            total.regents,
            Coin::REGENT.coin_symbol().character,
            total.barons,
            Coin::BARON.coin_symbol().character,
            total.squires,
            Coin::SQUIRE.coin_symbol().character,
        )
    }

    /// Describes the total score only in the relevant currency units i.e "2s" for 2 Copper Squires
    pub fn describe_summarised(&self) -> String {
        let total = self.determine_currency_total();

        let mut currency_parts : Vec<String> = Vec::new();

        if total.regents > 0 {
            currency_parts.push(
                format!("{}{}", total.regents, Coin::REGENT.coin_symbol().character)
            )
        }

        if total.barons > 0 {
            currency_parts.push(
                format!("{}{}", total.barons, Coin::BARON.coin_symbol().character)
            )
        }

        if total.squires > 0 {
            currency_parts.push(
                format!("{}{}", total.squires, Coin::SQUIRE.coin_symbol().character)
            )
        }

        currency_parts.join(" ")
    }

    /// Describes the total score in a beginner-friendly way only in the relevant currency units i.e "2 Copper Squires"
    pub fn describe_friendly(&self) -> String {
        let total = self.determine_currency_total();

        let mut currency_parts : Vec<String> = Vec::new();

        if total.regents > 0 {
            let coin_name = if total.regents > 1 { "Gold Regents" } else { "Gold Regent" };
            currency_parts.push(
                format!("{} {}", total.regents, coin_name)
            )
        }

        if total.barons > 0 {
            let coin_name = if total.barons > 1 { "Silver Barons" } else { "Silver Baron" };
            currency_parts.push(
                format!("{} {}", total.barons, coin_name)
            )
        }

        if total.squires > 0 {
            let coin_name = if total.squires > 1 { "Copper Squires" } else { "Copper Squire" };
            currency_parts.push(
                format!("{} {}", total.squires, coin_name)
            )
        }

        if currency_parts.len() == 1 {
            return currency_parts[0].to_string()
        }

        if currency_parts.len() == 2 {
            return currency_parts.join(" and ")
        }

        if currency_parts.len() == 3 {
            let regents = currency_parts[0].to_string();
            let barons = currency_parts[1].to_string();
            let squires = currency_parts[2].to_string();

            return format!("{}, {}, and {}", regents, barons, squires)
        } else {
            return "0 Copper Squires".to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::map::objects::loot::LootScore;

    #[test]
    pub fn test_describe_formally_1_regent() {
        // GIVEN a LootScore of exactly 240 Squires (1 Regents worth)
        let loot_score = LootScore {
            value_in_squires: 240,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("1R 0b 0s", loot_score.describe_formally());
    }

    #[test]
    pub fn test_describe_formally_1_baron() {
        // GIVEN a LootScore of exactly 12 Squires (1 Barons worth)
        let loot_score = LootScore {
            value_in_squires: 12,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("0R 1b 0s", loot_score.describe_formally());
    }

    #[test]
    pub fn test_describe_formally_1_squire() {
        // GIVEN a LootScore of exactly 1 Squire
        let loot_score = LootScore {
            value_in_squires: 1,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("0R 0b 1s", loot_score.describe_formally());
    }

    #[test]
    pub fn test_describe_formally_1_of_each() {
        // GIVEN a LootScore of exactly 253 Squires
        // Which is 1 Regent, 1 Baron, and 1 Squire
        let loot_score = LootScore {
            value_in_squires: 253,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("1R 1b 1s", loot_score.describe_formally());
    }

    #[test]
    pub fn test_describe_summarised_1_regent() {
        // GIVEN a LootScore of exactly 240 Squires (1 Regents worth)
        let loot_score = LootScore {
            value_in_squires: 240,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("1R", loot_score.describe_summarised());
    }

    #[test]
    pub fn test_describe_summarised_1_baron() {
        // GIVEN a LootScore of exactly 12 Squires (1 Barons worth)
        let loot_score = LootScore {
            value_in_squires: 12,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("1b", loot_score.describe_summarised());
    }

    #[test]
    pub fn test_describe_summarised_1_squire() {
        // GIVEN a LootScore of exactly 1 Squire
        let loot_score = LootScore {
            value_in_squires: 1,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("1s", loot_score.describe_summarised());
    }

    #[test]
    pub fn test_describe_summarised_1_of_each() {
        // GIVEN a LootScore of exactly 253 Squires
        // Which is 1 Regent, 1 Baron, and 1 Squire
        let loot_score = LootScore {
            value_in_squires: 253,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("1R 1b 1s", loot_score.describe_summarised());
    }

    #[test]
    pub fn test_describe_friendly_1_regent() {
        // GIVEN a LootScore of exactly 240 Squires (1 Regents worth)
        let loot_score = LootScore {
            value_in_squires: 240,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("1 Gold Regent", loot_score.describe_friendly());
    }

    #[test]
    pub fn test_describe_friendly_1_baron() {
        // GIVEN a LootScore of exactly 12 Squires (1 Barons worth)
        let loot_score = LootScore {
            value_in_squires: 12,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("1 Silver Baron", loot_score.describe_friendly());
    }

    #[test]
    pub fn test_describe_friendly_1_squire() {
        // GIVEN a LootScore of exactly 1 Squire
        let loot_score = LootScore {
            value_in_squires: 1,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("1 Copper Squire", loot_score.describe_friendly());
    }

    #[test]
    pub fn test_describe_friendly_1_of_each() {
        // GIVEN a LootScore of exactly 253 Squires
        // Which is 1 Regent, 1 Baron, and 1 Squire
        let loot_score = LootScore {
            value_in_squires: 253,
        };

        // WHEN we call to formally describe this,
        // it shows every currency unit even those that are 0
        assert_eq!("1 Gold Regent, 1 Silver Baron, and 1 Copper Squire", loot_score.describe_friendly());
    }
}

