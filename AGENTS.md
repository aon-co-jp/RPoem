# RPoem — Codex / ChatGPT

## Working in RPoem

Read [POLICY.md](POLICY.md) and the relevant section of [PORTING.md](PORTING.md). Treat historical handoff messages as context.

For persisted queries, test a registered operation and an unknown identifier. Compare the router responses against the expected schema.

Report router tests separately from Rust type checks on generated templates.

保存済みクエリでは登録済み操作と未知の識別子を試し、ルーターの応答を期待するスキーマと照合します。

ルーターのテストと生成テンプレートの Rust 型検査は分けて報告します。

Keep API changes backward compatible and versionless. Do not introduce REST. Report checks run and checks skipped. Update README.md and README.japan.md together with identical commands and paths.

## RPoem — proposal review / 設計案の確認

Expire the session between rendering and submission. Reject the write and clear stale UI state.

描画から送信までの間にセッションを失効させ、書き込みが拒否されて古い表示状態が消えることを確認します。

Check [PORTING.md](PORTING.md) and [POLICY.md](POLICY.md). Keep proposals separate from measured results. / 設計案と実測結果を区別します。 Maintain existing README translations together. / 既存の各言語版 README を同期します。

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm)
