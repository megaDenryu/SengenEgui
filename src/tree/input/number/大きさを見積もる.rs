//! 数値入力の大きさの見積もり。egui の `DragValue`(egui 0.32.3 の `widgets/drag_value.rs`)が、押せる姿で置くボタンの大きさを、描く前に求める。
//! ボタンの文字は、値を egui と同じ規則で表示する桁数(`aim_radius`・刻み・桁数の指定)で整形した文字であり、内余白と高さは、描くときと同じ式(`部品の置き方::calcボタンの寸法`)を通す。
//! 直接入力の編集中は egui が欄の文字を前置きと後置きなしで置くため、前置きか後置きを持つ数値入力では、編集中の幅がこの見積もりと食い違う。

use egui::emath::Numeric;

use super::数値入力型;
use crate::measure::{余白の画素, 大きさの見積もり, 置ける範囲, 縦横の論理画素, 論理画素, 長さの上限};
use crate::style::スタイル;
use crate::tree::大きさを見積もる材料;
use crate::tree::文字の折り返し方Kind;
use crate::部品の描き手の差し替え::部品の種類;

impl<M, 数: Numeric> 数値入力型<M, 数> {
    /// 押せる姿のボタンの大きさを、描く前に見積もる。置ける範囲には左右されない(文字は折り返さない)。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        _範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        let 様式 = 材料.eguiのスタイル();
        let 文字の様式 = 様式.drag_value_text_style.clone();
        let 文字 = 材料.calc書体の種類を指定した文字の大きさ(
            &self.表示する文字(材料),
            &スタイル::無指定,
            文字の様式.clone(),
            文字の折り返し方Kind::折り返さない,
            長さの上限::上限無し,
        );
        let 書体 = 文字の様式.resolve(様式);
        let 元の内余白 = 材料.ボタンの内余白();
        let 寸法 = 材料
            .部品の置き方(部品の種類::入力欄)
            .calcボタンの寸法(
                元の内余白,
                材料.押せる部品の最小の高さ(),
                false,
                材料.calc書体の物理画素へ丸めた1行の高さ(&書体),
            );
        let 横の余白 = 余白の画素::from四捨五入した論理画素(寸法.内余白.横).to論理画素();
        let 押せる部品の最小の幅 = 論理画素::生成する(様式.spacing.interact_size.x);
        大きさの見積もり::大きさ(縦横の論理画素::生成する(
            (文字.横 + 横の余白 * 2.0).大きい方(押せる部品の最小の幅),
            寸法.高さ,
        ))
    }

    /// ボタンに表示する文字。前置き・値・後置きの順に並べる。値は、egui の `DragValue` と同じ規則で、範囲へ収めてから整形する。
    fn 表示する文字(&self, 材料: &大きさを見積もる材料) -> String {
        let 刻み = self
            .刻み指定
            .map_or(if 数::INTEGRAL { 0.25 } else { 1.0 }, |刻み| 刻み.to_f64());
        let 最小の桁数 = self.小数点以下の桁数指定.unwrap_or(0);
        let 最大の桁数 = self.小数点以下の桁数指定.or(if 数::INTEGRAL { Some(0) } else { None });
        let 狙いの半径 = 材料.物理画素1つの長さ().倍精度の小数にする();
        let 自動の桁数 = usize::from_f64((狙いの半径 / 刻み.abs()).log10().ceil().clamp(0.0, 15.0));
        let 最大の桁数 = 最大の桁数.unwrap_or(自動の桁数 + 2).max(最小の桁数);
        let 自動の桁数 = 自動の桁数.clamp(最小の桁数, 最大の桁数);
        let 範囲の始め = self.範囲.start().to_f64();
        let 範囲の終わり = self.範囲.end().to_f64();
        let 値 = self
            .値
            .to_f64()
            .max(範囲の始め.min(範囲の終わり))
            .min(範囲の始め.max(範囲の終わり));
        let 数の文字 = 材料.eguiのスタイル().number_formatter.format(値, 自動の桁数..=最大の桁数);
        format!(
            "{}{}{}",
            self.前置き指定.as_deref().unwrap_or(""),
            数の文字,
            self.後置き指定.as_deref().unwrap_or("")
        )
    }
}
