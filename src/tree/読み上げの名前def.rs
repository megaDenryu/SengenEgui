//! 画面の読み上げの道具(OS のスクリーンリーダーなど)へ、部品の名前を出すための値。
//! egui は、部品の説明(`widget_info`)を呼んだ部品に名前と矩形を持つ節点を作る。読み上げの道具が無いときは何も起きない。

/// 読み上げの名前とは、画面の読み上げの道具が部品を呼ぶときの文字のことである。
/// 利用する側が部品へ渡すか、部品が持つ表示の文字から作る。節点の親は積まず、節点は名前と矩形だけを持つ。
#[derive(Clone)]
pub(crate) struct 読み上げの名前(String);

impl 読み上げの名前 {
    pub(crate) fn 新規(名前: impl Into<String>) -> Self {
        Self(名前.into())
    }

    /// 反応を返した部品に、種類と名前を持つ節点を足す。
    pub(crate) fn 反応へ付ける(&self, 反応: &egui::Response, 種類: egui::WidgetType) {
        反応.widget_info(|| egui::WidgetInfo::labeled(種類, 反応.enabled(), self.0.clone()));
    }

    /// 文字だけでは意味の読めないボタンに、説明を付ける。説明を、読み上げの名前にし、ポインタが乗ると、押せるときも押せないときも出す。
    /// 名前と、ポインタが乗ったときの説明の片方だけを付ける書き忘れを防ぐため、ボタンの説明は、必ずこの関数で付ける。
    pub(crate) fn ボタンの説明として付ける(
        &self,
        反応: egui::Response,
    ) -> egui::Response {
        self.反応へ付ける(&反応, egui::WidgetType::Button);
        反応
            .on_hover_text(self.0.clone())
            .on_disabled_hover_text(self.0.clone())
    }

    /// チェックボックスの反応に、名前と、入っているかを持つ節点を足す。
    pub(crate) fn チェックボックスへ付ける(
        &self,
        反応: &egui::Response,
        入っているか: bool,
    ) {
        反応.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::Checkbox,
                反応.enabled(),
                入っているか,
                self.0.clone(),
            )
        });
    }

    /// 区画(押せない矩形)に、名前と矩形だけを持つ節点を1つ出す。押すことも掴むことも受けないので、下の部品の操作を邪魔しない。
    pub(crate) fn 区画として出す(
        &self, ui: &egui::Ui, 識別子: egui::Id, 矩形: egui::Rect
    ) {
        let 反応 = ui.interact(矩形, 識別子, egui::Sense::hover());
        self.反応へ付ける(&反応, egui::WidgetType::Other);
    }
}
