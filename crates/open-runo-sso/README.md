# open-runo-sso — 一括ログイン(OIDC)

認可コード + PKCE(S256)。state / nonce は毎回新しく、state は1回だけ・開始したブラウザーだけ。
ID トークンは RS256(ring)で検証し、iss / aud / azp / exp / iat / nonce を確かめる。

## 調査の要点(2026-12-31)
- RFC 9700(OAuth の安全指針): 公開クライアントは PKCE 必須、秘密を持つ側にも推奨。値はログインごとに変える。
- Cosmo: SSO は OIDC 対応。Cosmo Cloud では SSO は Scale プランから、SCIM とログイン方法の制限は Enterprise。
- Rust: `openidconnect` / `jsonwebtoken` は構成により RUSTSEC-2026-0387・2023-0071 の影響がある。ここは ring だけを使う。

## 未実装
HTTPS の通信と画面の経路(呼ぶ側が行う)、SCIM との接続、SAML、複数台での状態共有、
実際の IdP(Keycloak など)との接続試験。
