//! @purpose 不透明度を持たない色。不透明度が効かない色の欄は、この型で色を受け取り、この型で色を答える。

/// 不透明な色とは、赤・緑・青を各1バイトで持ち、不透明度を持たない色の値のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct 不透明な色 {
    成分: [u8; 3],
}

impl 不透明な色 {
    /// 赤・緑・青の順の成分から作る。
    pub const fn from成分(成分: [u8; 3]) -> Self {
        Self { 成分 }
    }

    /// 赤・緑・青の順の成分。
    pub const fn 成分(self) -> [u8; 3] {
        self.成分
    }

    /// @contract 渡すのは不透明な色だけである。不透明度は捨てる。
    pub(super) fn from不透明なeguiの色(色: egui::Color32) -> Self {
        Self::from成分([色.r(), 色.g(), 色.b()])
    }

    pub(super) fn toeguiの色(self) -> egui::Color32 {
        let [赤, 緑, 青] = self.成分;
        egui::Color32::from_rgb(赤, 緑, 青)
    }
}
