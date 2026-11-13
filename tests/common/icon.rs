//! アイコンの試験の共通部。見本のSVG と、テクスチャの数と、描いた画像の塗りの色の読み取り。

use sengen_egui::アイコン;

/// 24×24 の枠いっぱいに、線で描いた丸と縦線を持つ見本のSVG。
pub const 見本のSVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M12 6v6"/></svg>"##;

/// 見本とは別のSVG（同じ形でも、別のアイコンとして覚える）。
pub const 別のSVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2"><path d="M4 12h16"/></svg>"##;

pub const 見本: アイコン = アイコン::svgの本文から作る(見本のSVG);
pub const 別の見本: アイコン = アイコン::svgの本文から作る(別のSVG);
pub const 読めない: アイコン = アイコン::svgの本文から作る("これは SVG ではない");

/// egui の本体が今、確保しているテクスチャの数。
pub fn 確保したテクスチャの数(eguiの本体: &egui::Context) -> usize {
    eguiの本体.tex_manager().read().num_allocated()
}
