//! スライダーの軌道の幅の決め方。既定・指定の幅・使える幅いっぱいの3つを区別し、egui へ渡す幅を求める。

use crate::measure::{論理画素, 長さの上限};
use crate::style::スタイル;
use crate::tree::大きさを見積もる材料;
use crate::tree::文字の折り返し方Kind;

/// 軌道の幅とは、スライダーのつまみが動く軌道の幅をどう決めるかの区別のことである。
#[derive(Clone, Copy)]
pub(super) enum 軌道の幅 {
    /// egui の既定の幅。
    既定,
    /// 指定の幅。
    指定(論理画素),
    /// 使える幅から、数値の欄と添える文字の分を差し引いた残りの全部。
    使える幅いっぱい,
}

/// 軌道の横に並ぶもの。使える幅いっぱいのときに差し引く幅を求めるために使う。
pub(super) struct 軌道の横に並ぶもの<'文字> {
    pub(super) 数値を表示する: bool,
    pub(super) 添える文字: Option<&'文字 str>,
}

impl 軌道の幅 {
    /// egui の間隔の設定へ軌道の幅を書く。既定なら何も書かない。
    pub(super) fn 間隔の設定へ書く(
        self,
        ui: &mut egui::Ui,
        横に並ぶもの: 軌道の横に並ぶもの<'_>,
    ) {
        let 幅 = match self {
            Self::既定 => return,
            Self::指定(幅) => 幅.eguiへ渡す値(),
            Self::使える幅いっぱい => {
                ui.available_width() - 横に並ぶもの.calc占める幅(ui)
            }
        };
        ui.spacing_mut().slider_width = 幅.max(0.0);
    }

    /// `間隔の設定へ書く` が決める軌道の幅と同じ式を、描く Ui を持たずに求める。既定なら、スタイルの既定の軌道の幅を返す。
    /// 使える幅いっぱいは、使える幅から横に並ぶものの幅を引いた残りで、使える幅が上限無しなら最小の幅(長さ0)である。
    pub(super) fn 見積もる(
        self,
        既定の幅: 論理画素,
        使える幅: 長さの上限,
        横に並ぶものの幅: 論理画素,
    ) -> 論理画素 {
        match (self, 使える幅) {
            (Self::既定, _) => 既定の幅,
            (Self::指定(幅), _) => 幅.大きい方(論理画素::ゼロ),
            (Self::使える幅いっぱい, 長さの上限::上限(使える)) => {
                (使える - 横に並ぶものの幅).大きい方(論理画素::ゼロ)
            }
            (Self::使える幅いっぱい, 長さの上限::上限無し) => 論理画素::ゼロ,
        }
    }
}

impl 軌道の横に並ぶもの<'_> {
    /// 数値の欄は egui の操作部品の標準の幅で、添える文字は描いたときの幅で見積もり、それぞれ部品の間隔を足す。
    fn calc占める幅(&self, ui: &egui::Ui) -> f32 {
        let 間隔 = ui.spacing().item_spacing.x;
        let 数値の欄 = if self.数値を表示する {
            ui.spacing().interact_size.x + 間隔
        } else {
            0.0
        };
        let 文字 = self.添える文字.map_or(0.0, |文字| {
            let 描いた文字 = egui::WidgetText::from(文字).into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Button,
            );
            描いた文字.size().x + 間隔
        });
        数値の欄 + 文字
    }

    /// `calc占める幅` と同じ式を、描く Ui を持たずに材料から求める。
    pub(super) fn calc見積もりの占める幅(
        &self,
        材料: &大きさを見積もる材料,
    ) -> 論理画素 {
        let 間隔 = 材料.部品の間隔().横;
        let 数値の欄 = if self.数値を表示する {
            論理画素::生成する(材料.eguiのスタイル().spacing.interact_size.x) + 間隔
        } else {
            論理画素::ゼロ
        };
        let 文字 = self.添える文字.map_or(論理画素::ゼロ, |文字| {
            材料
                .calcボタンの文字の大きさ(
                    文字,
                    &スタイル::無指定,
                    文字の折り返し方Kind::折り返さない,
                    長さの上限::上限無し,
                )
                .横
                + 間隔
        });
        数値の欄 + 文字
    }
}

/// 縦に置いたスライダーの軌道の高さを egui の間隔の設定へ書く。egui は縦のときも `slider_width` を軌道の長さに使う。指定が無ければ何も書かない。
pub(super) fn 縦の軌道の高さを書く(ui: &mut egui::Ui, 高さ: Option<論理画素>) {
    if let Some(高さ) = 高さ {
        ui.spacing_mut().slider_width = 高さ.eguiへ渡す値().max(0.0);
    }
}
