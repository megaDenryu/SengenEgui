//! パネルを置いた後の残り。画面の縁に付くパネルを Ui の中に置いたとき、残った矩形を、その描画の間だけ egui の本体の一時記憶へ書いておく。
//! egui の `available_rect` は、egui の本体へ直接置いたパネルでしか縮まず、Ui の中に置いたパネル(`show_inside`)では縮まない。
//! そのため、浮かぶ物を置ける領域は、Ui の中に置いたパネルの分を、ここに書いた矩形から読む。

/// パネルを置いた後の残りとは、ある描画(egui の pass)で、画面の縁に付くパネルを置いた直後に、親の Ui に残った矩形のことである。
/// 画面の縁に付くパネルとは、親の Ui が、根の中央パネルのほかに、パネル・ウィンドウ・モーダル・メニュー・スクロールする領域などの中に無い、上下左右のパネルのことである。
/// ビューポート(メインでないウインドウを含む)ごとに別に書き、描画の番号が今の描画と違う値は読まない。
#[derive(Clone, Copy, Debug)]
pub(crate) struct パネルを置いた後の残り {
    描画の番号: u64,
    矩形: egui::Rect,
}

impl パネルを置いた後の残り {
    /// 上下左右のパネルを置いた直後の親の Ui から、残りの矩形を一時記憶へ書く。親が画面の縁に付くパネルを置く Ui でなければ書かない。
    /// 同じ描画で後に書いた値が前の値を置き換える。パネルは前のパネルの残りの中に順に置かれるため、後の残りが前の残りに含まれる。
    pub(crate) fn 縁のパネルを置いた後に書く(親: &egui::Ui) {
        if !画面の縁に付くパネルの親か(親) {
            return;
        }
        let eguiの本体 = 親.ctx();
        let 鍵 = 一時記憶の鍵(eguiの本体);
        let 残り = Self {
            描画の番号: eguiの本体.cumulative_pass_nr(),
            矩形: 親.available_rect_before_wrap(),
        };
        eguiの本体.data_mut(|記憶| 記憶.insert_temp(鍵, 残り));
    }

    /// 今の描画で書いた残りの矩形を探す。今の描画でまだ書いていなければ None を返す。
    pub(super) fn find今の描画の矩形(eguiの本体: &egui::Context) -> Option<egui::Rect> {
        let 鍵 = 一時記憶の鍵(eguiの本体);
        let 今の描画の番号 = eguiの本体.cumulative_pass_nr();
        eguiの本体
            .data(|記憶| 記憶.get_temp::<Self>(鍵))
            .filter(|残り| 残り.描画の番号 == 今の描画の番号)
            .map(|残り| 残り.矩形)
    }
}

// 一時記憶の鍵。ビューポートごとに別の鍵にする。
// 注意: egui の本体の関数は、data の閉包の中から呼ぶとロックを二重に取って止まるため、鍵と描画の番号は閉包の外で読む。
fn 一時記憶の鍵(eguiの本体: &egui::Context) -> egui::Id {
    egui::Id::new("sengen_egui::パネルを置いた後の残り").with(eguiの本体.viewport_id())
}

// 親の Ui が、画面の縁に付くパネルを置く Ui か。親から根までの Ui の種類が、無い・枠・中央パネルだけで、中央パネルが1つまでなら、縁に付く。
// 根の中央パネル(egui の本体へ置いた中央パネル)の中は数え、パネルを並べた中央の区画の中や、縁のパネル・浮かぶ物の中に置いたパネルは数えない。
fn 画面の縁に付くパネルの親か(親: &egui::Ui) -> bool {
    let mut 中央パネルの数 = 0;
    for 祖先のui in 親.stack().iter() {
        match 祖先のui.kind() {
            None | Some(egui::UiKind::Frame) => {}
            Some(egui::UiKind::CentralPanel) => 中央パネルの数 += 1,
            Some(_) => return false,
        }
    }
    中央パネルの数 <= 1
}
