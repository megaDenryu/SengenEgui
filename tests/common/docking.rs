//! パネルを並べる容器の試験の共通部。800×600 の画面に並べ方を描き、発した並べ方の変更を受け取った順に並べ方へ置き換えて、
//! 利用する側と同じように次のフレームを描く。メインでないウインドウを OS のウインドウとして開く試験の段取りは docking_viewport.rs、
//! 試験に使う木と並べ方の作り方は docking_tree.rs にある。

use sengen_egui::{
    アイコン, パネルの並べ方, パネルを並べる, 並べ方の変更, 文字表示
};

/// 試験のパネルとは、試験で枠へ置くパネルを見分ける値のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum 試験のパネル {
    甲,
    乙,
    丙,
}

/// 試験の画面が `パネルを並べる` へ渡す容器の識別子。
pub const 試験の容器の識別子: &str = "試験の並べ方";

pub type 試験の結果 = Result<(), Box<dyn std::error::Error>>;
pub type 試験の並べ方 = パネルの並べ方<試験のパネル>;

/// メインのウインドウの画面の上の矩形。
pub const メインの矩形: egui::Rect =
    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(800.0, 600.0));
/// メインのウインドウの中の左上の、画面の上の位置。画面の左上からずらし、原点を足し忘れる誤りを試験で捕まえる。
pub const メインの中の左上: egui::Vec2 = egui::vec2(100.0, 50.0);

/// 試験の画面とは、egui の本体と、利用する側が持つ並べ方と、これまでに受け取った並べ方の変更の組のことである。
pub struct 試験の画面 {
    pub 本体: egui::Context,
    pub 並べ方: 試験の並べ方,
    pub 変更の並び: Vec<並べ方の変更<試験のパネル>>,
    /// 甲のタブの題名の前に置くアイコン。
    pub 甲のアイコン: Option<アイコン>,
    /// タブの帯にメインのウインドウの題の帯を兼ねさせるか。
    pub 題の帯を兼ねる: bool,
}

impl 試験の画面 {
    /// 並べ方を描く画面。メインでないウインドウは、メインのウインドウの中へ重ねて描く。
    pub fn new(並べ方: 試験の並べ方) -> Self {
        Self {
            本体: egui::Context::default(),
            並べ方,
            変更の並び: Vec::new(),
            甲のアイコン: None,
            題の帯を兼ねる: false,
        }
    }

    /// 出来事を入れて1フレーム描き、発した並べ方の変更を受け取った順に並べ方へ置き換え、egui の出力を返す。
    pub fn 描く(&mut self, 出来事一覧: Vec<egui::Event>) -> egui::FullOutput {
        let メインの様子 = egui::ViewportInfo {
            inner_rect: Some(メインの矩形.translate(メインの中の左上)),
            outer_rect: Some(メインの矩形.translate(メインの中の左上)),
            native_pixels_per_point: Some(1.0),
            ..Default::default()
        };
        let 入力 = egui::RawInput {
            events: 出来事一覧,
            screen_rect: Some(メインの矩形),
            viewports: std::iter::once((egui::ViewportId::ROOT, メインの様子)).collect(),
            ..Default::default()
        };
        let mut 受け取った = Vec::new();
        let 出力 = self.本体.run(入力, |本体| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(本体, |ui| {
                    受け取った = 木を組む(&self.並べ方, self.甲のアイコン, self.題の帯を兼ねる)
                        .描画して集める(ui)
                });
        });
        for 変更 in 受け取った {
            self.並べ方 = 変更.新しい並べ方().clone();
            self.変更の並び.push(変更);
        }
        出力
    }

    /// 左ボタンで始点から終点までドラッグする全フレームを描く。最初のフレームは配置を決めるためだけに描く。
    pub fn 左ドラッグする(&mut self, 始点: egui::Pos2, 終点: egui::Pos2) {
        let _ = self.描く(vec![]);
        let _ = self.描く(vec![egui::Event::PointerMoved(始点), 左ボタン(始点, true)]);
        for 位置 in [始点.lerp(終点, 0.25), 始点.lerp(終点, 0.5), 終点] {
            let _ = self.描く(vec![egui::Event::PointerMoved(位置)]);
        }
        let _ = self.描く(vec![左ボタン(終点, false)]);
        let _ = self.描く(vec![]);
    }

    /// 位置を左ボタンで押して放す全フレームを描く。
    pub fn 左クリックする(&mut self, 位置: egui::Pos2) {
        let _ = self.左クリックしてメインへの命令を集める(位置);
    }

    /// 位置を左ボタンで押して放す全フレームを描き、メインのウインドウへ送った命令を集めて返す。
    pub fn 左クリックしてメインへの命令を集める(
        &mut self,
        位置: egui::Pos2,
    ) -> Vec<egui::ViewportCommand> {
        [
            self.描く(vec![]),
            self.描く(vec![egui::Event::PointerMoved(位置), 左ボタン(位置, true)]),
            self.描く(vec![左ボタン(位置, false)]),
        ]
        .into_iter()
        .flat_map(メインへの命令)
        .collect()
    }

    /// 左ボタンで始点から終点までドラッグする全フレームを描き、メインのウインドウへ送った命令を集めて返す。
    pub fn 左ドラッグしてメインへの命令を集める(
        &mut self,
        始点: egui::Pos2,
        終点: egui::Pos2,
    ) -> Vec<egui::ViewportCommand> {
        let mut 出力の並び = vec![
            self.描く(vec![]),
            self.描く(vec![egui::Event::PointerMoved(始点), 左ボタン(始点, true)]),
        ];
        for 位置 in [始点.lerp(終点, 0.5), 終点] {
            出力の並び.push(self.描く(vec![egui::Event::PointerMoved(位置)]));
        }
        出力の並び.push(self.描く(vec![左ボタン(終点, false)]));
        出力の並び.into_iter().flat_map(メインへの命令).collect()
    }
}

fn メインへの命令(出力: egui::FullOutput) -> Vec<egui::ViewportCommand> {
    出力
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map(|出力| 出力.commands.clone())
        .unwrap_or_default()
}

fn 左ボタン(位置: egui::Pos2, 押した: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: 位置,
        button: egui::PointerButton::Primary,
        pressed: 押した,
        modifiers: egui::Modifiers::default(),
    }
}

/// 並べ方を描く木。甲と乙の題名は空にし、タブの「×」の位置を題名の幅に依らず決められるようにする。
fn 木を組む(
    並べ方: &試験の並べ方,
    甲のアイコン: Option<アイコン>,
    題の帯を兼ねる: bool,
) -> sengen_egui::ノード<並べ方の変更<試験のパネル>> {
    let 容器 = パネルを並べる(試験の容器の識別子, 並べ方, |変更| 変更);
    let 容器 = if 題の帯を兼ねる {
        容器.タブの帯をメインのウインドウの題の帯にする()
    } else {
        容器
    };
    let 容器 = match 甲のアイコン {
        Some(アイコン) => 容器.タブのアイコンを置く(試験のパネル::甲, &アイコン),
        None => 容器,
    };
    容器
        .パネルを置く(試験のパネル::甲, "", 文字表示("甲の中身"))
        .パネルを置く(試験のパネル::乙, "", 文字表示("乙の中身"))
        .パネルを置く(試験のパネル::丙, "", 文字表示("丙の中身"))
        .into()
}
