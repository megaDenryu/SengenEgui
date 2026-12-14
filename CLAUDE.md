# SengenEgui

- 全プロジェクト共通の規約の正本はサブモジュール `.claude/GlobalAI` である。設定フォルダ(`~/.claude`。Claude Code の設定を置くフォルダ)に生成物が無いセッション(クラウドなど)は、`.claude/GlobalAI/rules/GlobalAIをサブモジュールで持つとき.md` を読む。
- サブエージェントは、自分の定義に書かれたファイルと、`.claude/リポジトリ固有の事情/<自分の名前>.md`(あれば)を読む。定義を持たない体には、起動した者が命令で読むファイルを指定する。
- `.claude/GlobalAI` は、`.gitmodules` で `update = none` にしてある。SengenEgui を git 依存で使う側の cargo が、サブモジュールまで再帰で取りに行き、非公開の GlobalAI まで取りに行かないようにするためである。そのため、クローンした後の `git submodule update --init` では GlobalAI が入らない。取り込むときは、リポジトリのルートで `git submodule update --init --checkout .claude/GlobalAI` を実行する。
