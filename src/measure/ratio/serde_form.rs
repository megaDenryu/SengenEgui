//! 割合の保存の形。割合を数1つとして書き、読むときは 0 以上 1 以下かを確かめる。
//! serde の導出に任せると範囲外の数をそのまま割合にしてしまうため、読む側を手で書く。

use super::割合;

impl serde::Serialize for 割合 {
    fn serialize<書き手: serde::Serializer>(
        &self,
        書き手: 書き手,
    ) -> Result<書き手::Ok, 書き手::Error> {
        書き手.serialize_f32(self.0)
    }
}

impl<'de> serde::Deserialize<'de> for 割合 {
    fn deserialize<読み手: serde::Deserializer<'de>>(
        読み手: 読み手,
    ) -> Result<Self, 読み手::Error> {
        let 値 = f32::deserialize(読み手)?;
        Self::生成する(値).map_err(serde::de::Error::custom)
    }
}
