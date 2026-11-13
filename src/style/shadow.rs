//! 影。枠の外側へ落とす、ずれとぼかしのある影の指定である。
//! 数値は egui の影と同じく整数の画素で持つ（ずれは負も取れ、ぼかしと広がりは0以上）。

use crate::measure::{余白の画素, 角丸の画素};

/// 影の指定とは、枠の下へ落とす影の色・ずれ・ぼかし・広がりのことである。
/// 旧来の Web の `box-shadow` に当たる。ぼかしを0にすると輪郭のはっきりした影になる。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct 影の指定 {
    /// 影の色。半透明の黒など、透けた色を指定する。
    pub 色: egui::Color32,
    /// 枠から右へずらす画素数。負なら左へずらす。
    pub 横ずれ: 余白の画素,
    /// 枠から下へずらす画素数。負なら上へずらす。
    pub 縦ずれ: 余白の画素,
    /// 影の輪郭をぼかす幅。
    pub ぼかし: 角丸の画素,
    /// 影を枠の大きさより外へ広げる幅。
    pub 広がり: 角丸の画素,
}

impl 影の指定 {
    /// 色・ずれ・ぼかしを指定して作る。広がりは0になる。
    pub const fn 新規(
        色: egui::Color32,
        横ずれ: 余白の画素,
        縦ずれ: 余白の画素,
        ぼかし: 角丸の画素,
    ) -> Self {
        Self {
            色,
            横ずれ,
            縦ずれ,
            ぼかし,
            広がり: 角丸の画素::生成する(0),
        }
    }

    /// 広がりを置き換えた影を返す。自身は変更しない。
    #[must_use]
    pub const fn 広がりを変える(self, 広がり: 角丸の画素) -> Self {
        Self { 広がり, ..self }
    }

    /// egui の枠へ渡す影へ写す。
    pub(crate) fn eguiへ渡す値(self) -> egui::Shadow {
        egui::Shadow {
            offset: [self.横ずれ.eguiへ渡す値(), self.縦ずれ.eguiへ渡す値()],
            blur: self.ぼかし.eguiへ渡す値(),
            spread: self.広がり.eguiへ渡す値(),
            color: self.色,
        }
    }
}
