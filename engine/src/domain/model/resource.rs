use crate::domain::model::value_objects::{Amount, Rate};
use serde::{Deserialize, Serialize};

/// 国の資源（金、兵、米、人口）を管理する構造体
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resource {
    /// 所持金
    pub kin: Amount,
    /// 兵数
    pub hei: Amount,
    /// 備蓄米
    pub kome: Amount,
    /// 人口
    pub jinko: Amount,
}

impl Resource {
    /// 新しい資源セットを作成します
    pub fn new(kin: u32, hei: u32, kome: u32, jinko: u32) -> Self {
        Self {
            kin: Amount::new(kin),
            hei: Amount::new(hei),
            kome: Amount::new(kome),
            jinko: Amount::new(jinko),
        }
    }

    /// 徴兵は一人につき金0.5、人口は既存兵に加えて新兵の2倍が必要。
    /// 忠誠の低下をどこまで許容するかはプレイヤーが判断する。
    pub fn recruitment_limit(&self) -> Amount {
        (self.kin + self.kin).min((self.jinko - self.hei).mul_percent(50))
    }

    /// 指定された資源を消費可能かチェックします
    pub fn can_consume(&self, kin: Amount, hei: Amount, kome: Amount, jinko: Amount) -> bool {
        self.kin >= kin
            && self.hei >= hei
            && self.kome >= kome
            && (jinko == Amount::zero() || self.jinko >= jinko + self.hei)
    }

    /// 資源を消費します。不足している場合はエラーを返します。
    pub fn consume(
        &mut self,
        kin: Amount,
        hei: Amount,
        kome: Amount,
        jinko: Amount,
    ) -> Result<(), crate::domain::error::DomainError> {
        if !self.can_consume(kin, hei, kome, jinko) {
            return Err(crate::domain::error::DomainError::InsufficientResource(
                "資源が不足しています".to_string(),
            ));
        }
        self.kin -= kin;
        self.hei -= hei;
        self.kome -= kome;
        self.jinko -= jinko;
        Ok(())
    }

    /// 資源を追加します
    pub fn add(&mut self, kin: Amount, hei: Amount, kome: Amount, jinko: Amount) {
        self.kin += kin;
        self.hei += hei;
        self.kome += kome;
        self.jinko += jinko;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recruitment_limit_uses_internal_precision() {
        // 金10.5で21人。人口差41.99なら20人。兵が人口を超えても負にならない。
        for (gold, population, expected) in [(1050, 6000, 21), (3000, 5199, 20), (3000, 900, 0)] {
            let resources = Resource::new(gold, 1000, 0, population);
            assert_eq!(resources.recruitment_limit().to_display().value(), expected);
        }
    }

    #[test]
    fn test_can_consume_jinko_zero() {
        let resource = Resource::new(100, 10, 100, 1000);
        // jinko == 0 の場合は、(jinko == Amount::zero() || self.jinko >= jinko + self.hei) がパスする
        assert!(resource.can_consume(
            Amount::new(100),
            Amount::new(10),
            Amount::new(100),
            Amount::zero()
        ));
    }

    #[test]
    fn test_can_consume_jinko_boundary() {
        // self.jinko >= jinko + self.hei
        // 1000 >= 990 + 10  -> OK
        let resource = Resource::new(100, 10, 100, 1000);
        assert!(resource.can_consume(
            Amount::zero(),
            Amount::zero(),
            Amount::zero(),
            Amount::new(990)
        ));

        // 1000 >= 991 + 10 -> NG (1000 < 1001)
        assert!(!resource.can_consume(
            Amount::zero(),
            Amount::zero(),
            Amount::zero(),
            Amount::new(991)
        ));
    }

    #[test]
    fn test_can_consume_other_resources() {
        let resource = Resource::new(100, 10, 100, 1000);
        assert!(resource.can_consume(
            Amount::new(100),
            Amount::new(10),
            Amount::new(100),
            Amount::zero()
        ));
        assert!(!resource.can_consume(
            Amount::new(101),
            Amount::new(10),
            Amount::new(100),
            Amount::zero()
        ));
        assert!(!resource.can_consume(
            Amount::new(100),
            Amount::new(11),
            Amount::new(100),
            Amount::zero()
        ));
        assert!(!resource.can_consume(
            Amount::new(100),
            Amount::new(10),
            Amount::new(101),
            Amount::zero()
        ));
    }
}

/// 国の開発状況（石高、町、忠誠度）を管理する構造体
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevelopmentStats {
    /// 石高（農業生産力）
    pub kokudaka: Amount,
    /// 町ランク（商業発展度）
    pub machi: Amount,
    /// 国民の忠誠度
    pub tyu: Rate,
}

impl DevelopmentStats {
    /// 新しい開発統計を作成します
    pub fn new(kokudaka: u32, machi: u32, tyu: u32) -> Self {
        Self {
            kokudaka: Amount::new(kokudaka),
            machi: Amount::new(machi),
            tyu: Rate::new(tyu),
        }
    }
}
