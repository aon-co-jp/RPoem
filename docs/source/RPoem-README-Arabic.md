# open-runo

**منصة GraphQL Federation / إطار عمل ويب مبني بلغة Rust وإطار Poem**
— ميزات الخطة المدفوعة من WunderGraph Cosmo، متاحة الآن كمصدر مفتوح.
مزوّدة بذكاء اصطناعي ذاتي التعلّم (بدون الحاجة لعقود مع نماذج لغوية خارجية).

📖 لغات أخرى: [日本語](README-Japan.md) / [English](README-English.md) ·
لدمج المشروع في مشاريع أخرى راجع **[PORTING.md](PORTING.md)**.

## ما هو open-runo؟

مع تزايد الخدمات المصغرة تتكاثر واجهات REST API (جحيم BFF، انفجار الإصدارات
`/v1 /v2`، إدارة نقاط نهاية خارجة عن السيطرة). يحل open-runo هذه المشكلة من
جذورها باستخدام **GraphQL Federation + VersionlessAPI**. الميزات التي يوفرها
WunderGraph Cosmo (المكتوب بلغة Go) فقط في خططه المدفوعة (Launch/Scale/Enterprise)
تم تنفيذها هنا **بالكامل بلغة Rust خالصة، مجانًا، كمصدر مفتوح**.

## مقارنة الميزات

| الميزة | Cosmo المجاني | Cosmo المدفوع | **open-runo** |
|---|:---:|:---:|:---:|
| GraphQL Federation / Schema Registry | ✅ | ✅ | ✅ |
| Persisted Queries | — | ✅ | ✅ **مجانًا** |
| RBAC دقيق التحكم | — | ✅ | ✅ **مجانًا** |
| SSO (OIDC / JWKS RS256) | — | ✅ | ✅ **مجانًا** |
| توفير SCIM 2.0 | — | ✅ | ✅ **مجانًا** |
| سجل تدقيق | — | ✅ | ✅ **مجانًا** |
| حدود الطلبات/الفريق/مدة الاحتفاظ | نعم | مخفّفة | **لا توجد** |

### ميزات حصرية في open-runo

- 🧠 ذكاء اصطناعي ذاتي التعلّم (بدون تكاليف نماذج لغوية خارجية) — تخزين مؤقت تكيّفي لصفحات HTML
- 🔑 KeyGuardian — إدارة كاملة وآلية لمفاتيح API (إصدار/إلغاء عبر SCIM)
- 🗄️ DUAL DATABASE — مزامنة MongoDB مع aruaru-db، تحقق وإصلاح تلقائيان
- 📦 نقل واستعادة سهلان — كل البيانات وحالة الذكاء الاصطناعي في ملف JSON واحد قابل للنقل
- 🔀 تحويل المحركات والتكامل الموزّع — تحويل MySQL→PostgreSQL→CockroachDB بأمر واحد
- ⚡ VersionlessAPI — تجنب إنشاء `/v1 /v2` عبر محرك قواعد توافق
- 🖥️ تطبيق سطح مكتب Tauri 2 (TypeScript + Bootstrap 5)

## البدء السريع

```bash
git clone https://github.com/aon-co-jp/open-runo
cd open-runo
cargo test --workspace          # 342 اختبارًا (361 مع --all-features)
cargo run -p open-runo-gateway  # تشغيل خادم GraphQL (دون الحاجة إلى REST API)
```

## بنية Workspace (15 حزمة)

يتكون من `open-runo-router` (بوابة REST/مصادقة/تدقيق)،
`open-runo-gateway` (نقطة نهاية GraphQL)، `open-runo-federation` (تركيب المخططات)،
`open-runo-db` (تجريد متعدد المحركات)، وغيرها. التفاصيل: [docs/architecture.md](docs/architecture.md).

## مشاريع ذات صلة

توجد بنية مستهدفة تجمع بين `open-web-server` وهذا المستودع و`open-runo`
وPostgreSQL و`aruaru-db` و`open-raid-z`، مصممة لمنع فقدان عناصر الشراء
والبيانات المالية/بيانات الأوراق المالية عبر الشبكة في ألعاب الإنترنت
ثلاثية الأبعاد (نقل رباعي التكرار وكتابة قاعدة بيانات رباعية التكرار،
مُنقّحة بتاريخ 2026-07-11). يمكن لـ poem-cosmo-tauri المشاركة كـ
Federation Gateway/خلفية ضمن هذه البنية (للاطلاع على الصورة الكاملة راجع
`README.md`/`CLAUDE.md` الخاصين بـ
[open-web-server](https://github.com/aon-co-jp/open-web-server)).

## الترخيص

Apache-2.0 OR MIT (اختر ما يناسبك). للمساهمة راجع [CONTRIBUTING.md](CONTRIBUTING.md).

## DUAL DB · aruaru-db + MongoDB

انسخ البيانات احتياطيًا وتحقق منها قبل التبديل.

`--features dual · DUAL_ARUARU_URL · DUAL_MONGODB_URI · DUAL_MONGODB_DATABASE`


## VPS · site-check

فحص المحتوى المحلي كل 15 دقيقة · [PORTING.md](PORTING.md)

```sh
python3 -I /opt/site-check/RPoem/check.py /opt/site-check/RPoem/site.json --all
journalctl -u site-check@RPoem.service -n 12
```
