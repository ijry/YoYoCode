<h1 align="center">
  <a href="https://ijry.github.io/yoyocode-docs"><img src="../../public/icon.svg" alt="YoYoCode logo" width="64" align="absmiddle" /></a> YoYoCode
</h1>

<p align="center">
  <a href="https://github.com/ijry/YoYoCode"><img src="https://img.shields.io/github/stars/ijry/YoYoCode?style=flat&color=e91e63" alt="GitHub stars" /></a>
  <a href="https://github.com/ijry/YoYoCode/releases/latest"><img src="https://img.shields.io/github/v/release/ijry/YoYoCode?style=flat&color=e91e63" alt="Latest release" /></a>
  <a href="https://github.com/ijry/YoYoCode/releases"><img src="https://img.shields.io/github/downloads/ijry/YoYoCode/total?style=flat&color=e91e63" alt="Total downloads" /></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/ijry/YoYoCode?style=flat&color=e91e63" alt="License" /></a>
  <a href="https://ijry.github.io/yoyocode-docs"><img src="https://img.shields.io/badge/docs-yoyocode--docs-3451b2?style=flat" alt="Documentation" /></a>
  <a href="https://ijry.github.io/yoyocode-docs/getting-started/installation"><img src="https://img.shields.io/badge/macOS%20%7C%20Windows%20%7C%20Linux%20%7C%20Docker%20%7C%20iOS%20%7C%20Android-03a9f4?style=flat" alt="Platforms: macOS, Windows, Linux, Docker, iOS, Android" /></a>
</p>

<p align="center">
  <sub><a href="./README.en.md">English</a> · <a href="../../README.md">简体中文</a> · <a href="./README.zh-TW.md">繁體中文</a> · <a href="./README.ja.md">日本語</a> · <a href="./README.ko.md">한국어</a> · <a href="./README.es.md">Español</a> · <a href="./README.de.md">Deutsch</a> · <a href="./README.fr.md">Français</a> · <a href="./README.pt.md">Português</a> · <strong>العربية</strong></sub>
</p>

<p align="center">
  <strong>مساحة العمل البرمجية متعددة الوكلاء.</strong><br/>
  شغّل كل وكلاء البرمجة بالذكاء الاصطناعي في مكان واحد — ودعهم يعملون معًا.
</p>

<h3 align="center"><a href="https://github.com/ijry/YoYoCode/releases/latest"><ins>تنزيل YoYoCode</ins></a> · <a href="https://ijry.github.io/yoyocode-docs"><ins>التوثيق</ins></a> · <a href="https://getmcode.lingyun.net"><ins>App · getmcode.lingyun.net</ins></a></h3>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/workspace-dark.png" />
    <img src="../images/workspace-light.png" alt="مساحة عمل YoYoCode: محادثة مع وكيل بجوار فروقاتها الحيّة وملفات المشروع" width="960" />
  </picture>
</p>

<table>
  <tr>
    <td width="50%" valign="top">🧩 <strong>واجهة واحدة لكل الوكلاء</strong><br/>عشرون وكيلاً مدمجًا، ويمكن لأي وكيل متوافق مع ACP الانضمام — ويُعرض عملهم جميعًا كمحادثة منظَّمة موحّدة، لا كطرفية.</td>
    <td width="50%" valign="top">🔎 <strong>جلسات تنتقل معك</strong><br/>استورد السجل الذي يحفظه كل وكيل على القرص، وابحث فيه، واستأنفه، ثم سلّمه إلى وكيل آخر.</td>
  </tr>
  <tr>
    <td width="50%" valign="top">🤝 <strong>وكلاء يعملون معًا</strong><br/>فوّض العمل عبر الوكلاء بـ <code>@</code>، أو ضع في الطابور مهامَّ قيد الانتظار تعمل دون إشراف، كلٌّ في شجرة عملها الخاصة.</td>
    <td width="50%" valign="top">🌍 <strong>أينما تعمل</strong><br/>تطبيق سطح المكتب، وخادم مستضاف ذاتيًا أو Docker، وiPhone وiPad وAndroid — وكذلك Telegram أو Lark أو WeChat.</td>
  </tr>
</table>

## 🆚 مقارنة مع Codeg (المصدر)

[YoYoCode](https://github.com/ijry/YoYoCode) هو نسخة (fork) من [spacering-net/codeg](https://github.com/spacering-net/codeg). كل ما يفعله المصدر موجود هنا، ويضيف القدرة على:

| الميزة | ما تضيفه |
|---|---|
| **📬 طابعة رسائل دائمة يديرها الخلفية** | يتولى الخلفية Rust الإدارة الكاملة لحجز الرسائل وتسليمها — حجز ذري مع تأكيد التسليم، وحماية من إحياء الحفظ القديم، ومحفزات عند التشغيل / فحص كل 30 ثانية / تغيير حالة الدورة. حتى دون نافذة أو اتصال مفتوح، يفتح الجلسة ويعيد الاتصال بنفسه لتستمر المهام في الطابعة دون إشراف. |
| **⏸️ الإمساك عند الإيقاف، والاستئناف بعد الأخطاء** | إيقاف الدورة يدوياً يمسك الرسائل المترابطة بدلاً من تركها تتالي في الدورة التالية؛ الدورة الفاشلة تتوقف عند نقطة استعادة محفوظة وتستأنف في نفس السياق، ولا تُحرر الرسائل اللاحقة إلا بعد نجاح حقيقي. |
| **⏰ إرسال رسائل الجلسة مجدولاً** | حدد وقتاً فيُرسل الرسالة تلقائياً، مع إعدادات مسبقة 30 دقيقة / ساعتين. مثالي للإرسال دون إشراف مباشر بعد إعادة ضبط الحصة — الرسالة المجدولة تنتظر موعدها دون حجب بقية الطابعة. |
| **🌐 وصول عام عبر Tailscale Funnel** | انشر خدمة الويب على عنوان HTTPS عام بنقرة واحدة — مع تسجيل الدخول والتفويض، والموافقة على الأجهزة والتمييز بين مشكلات DNS، وتنظيف التعيينات الخاصة به. رموز الاقتران **MCode v2** تتبع العنوان الحالي وتحمل رمز الوصول. |
| **📷 أداة لقطات شاشة متكاملة** | جمّد الشاشة واختر من النوافذ المرئية حسب ترتيب التراص مع معاينة عند التحويم، أو اسحب لتحديد منطقة حرة. ثم يمكنك التحريك وتغيير الحجم والتعليق والتثبيت والحفظ أو النسخ. على macOS تلتقط أداة مساعدة مصادق عليها قصيرة العمر عبر ScreenCaptureKit بشكل أصلي. |
| **🧠 تبديل النموذج ومزودو ZCode** | تُحفظ تغييرات النموذج داخل الجلسة وتُعرض في سجل المحادثة؛ وتضيف إعدادات ZCode قائمة منسدلة للمزود لتثبيت `ZCODE_PROVIDER` على حساب معين. |
| **📚 ورشة القصص المصورة** | تحسين تدفق الإنشاء في ورشة القصص المصورة. |

للقائمة الكاملة لتغييرات النسخة وكيفية مواكبة المصدر، راجع [PLUS-PATCHES.md](../../docs/PLUS-PATCHES.md).

## ✨ المزايا

<table>
<tr>
<td width="50%" valign="middle">

### المساعدون الشخصيون

مساعدون لكل منهم شخصيته وذاكرته. تحدّث معهم في صفحتهم أو اذكرهم بـ `@` في أي محادثة؛ يوزّعون العمل ويتابعونه حتى طلب الدمج (PR).

[التوثيق ←](https://docs.codeg.app/guide/assistants) · [التفضيلات ←](https://docs.codeg.app/guide/assistant-preferences)

</td>
<td width="50%" valign="middle">

- **يوزّعون العمل** ويتحقّقون من النتائج
- **يراقبون طلبات الدمج** وينقلون ملاحظات المراجعة
- **يجيبون عن أسئلة الوكلاء** نيابةً عنك
- **يُطلعونك أولًا بأول** بموجز صباحي

</td>
</tr>
<tr>
<td width="50%" valign="middle">

### واجهة واحدة لكل الوكلاء

20 وكيلًا مدمجًا وأي وكيل ACP، في محادثة واحدة مع بطاقات أدوات وفروق مباشرة وردود تفاعلية.

[التوثيق ←](https://ijry.github.io/yoyocode-docs/guide/supported-agents) · [الوكلاء المخصّصون ←](https://ijry.github.io/yoyocode-docs/guide/custom-agents) · [عرض الواجهة ←](https://ijry.github.io/yoyocode-docs/guide/skills#cards-tables-and-charts-in-replies)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/agents-dark.gif" />
  <img src="../images/features/agents-light.gif" alt="واجهة واحدة لكل الوكلاء" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### كل جلسة قابلة للبحث

استورد الجلسات وابحث فيها واستأنفها. شاركها مع الوكلاء عبر `@` ونظّمها بالوسوم.

[التوثيق ←](https://ijry.github.io/yoyocode-docs/guide/aggregation) · [الوسوم ←](https://ijry.github.io/yoyocode-docs/guide/workspace#tag-conversations)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/sessions-dark.gif" />
  <img src="../images/features/sessions-light.gif" alt="كل جلسة قابلة للبحث" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### التعاون متعدد الوكلاء

فوّض المهام عبر `@`. يعمل الوكلاء بالتوازي ويعرضون تقدّمهم مباشرة في محادثتك.

[التوثيق ←](https://ijry.github.io/yoyocode-docs/guide/multi-agent)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/multi-agent-dark.gif" />
  <img src="../images/features/multi-agent-light.gif" alt="التعاون متعدد الوكلاء" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### مهامّ قيد الانتظار تعمل دون إشراف

شغّل المهام فورًا أو بجدول زمني في أشجار عمل مستقلة. الوكلاء يعملون وأنت تراجع التغييرات وتوافق عليها.

[التوثيق ←](https://ijry.github.io/yoyocode-docs/guide/tasks) · [المعالجة التلقائية ←](https://ijry.github.io/yoyocode-docs/guide/repository#let-it-pick-items-up-by-itself)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/todos-dark.gif" />
  <img src="../images/features/todos-light.gif" alt="مهامّ قيد الانتظار تعمل دون إشراف" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### لوحة لا نهائية

رتّب المحادثات والملفات والطرفيات والملاحظات على لوحة لا نهائية. كل الوكلاء أمامك.

[التوثيق ←](https://ijry.github.io/yoyocode-docs/guide/canvas)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/canvas-dark.gif" />
  <img src="../images/features/canvas-light.gif" alt="لوحة لا نهائية" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### سطح المكتب والخادم والأجهزة المحمولة وقنوات المحادثة

سطح المكتب أو الخادم أو Docker أو الهاتف. تواصل مع وكلائك أيضًا عبر Telegram وLark وWeChat.

[التوثيق ←](https://ijry.github.io/yoyocode-docs/getting-started/deployment) · [مساحات العمل البعيدة ←](https://ijry.github.io/yoyocode-docs/guide/workspace#desktop-and-browser) · [← getmcode.lingyun.net](https://getmcode.lingyun.net) · [قنوات المحادثة ←](https://ijry.github.io/yoyocode-docs/guide/chat-channels)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/anywhere-dark.gif" />
  <img src="../images/features/anywhere-light.gif" alt="سطح المكتب والخادم والأجهزة المحمولة وقنوات المحادثة" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### مستندات Office والبحث العلمي

أنشئ ملفات Office بمعاينة مباشرة وافتح ملفات PDF. مهارات البحث متاحة لكل وكيل.

[التوثيق ←](https://ijry.github.io/yoyocode-docs/guide/office) · [البحث العلمي ←](https://ijry.github.io/yoyocode-docs/guide/research)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/office-dark.gif" />
  <img src="../images/features/office-light.gif" alt="مستندات Office والبحث العلمي" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### استخدام المتصفح والحاسوب

شارك الصفحات والأخطاء من متصفح سطح المكتب. استخدام الحاسوب (معاينة) يتحكم بالنوافذ المشتركة.

[التوثيق ←](https://ijry.github.io/yoyocode-docs/guide/browser) · [استخدام الحاسوب ←](https://ijry.github.io/yoyocode-docs/guide/computer-use)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/browser-dark.gif" />
  <img src="../images/features/browser-light.gif" alt="استخدام المتصفح والحاسوب" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### سطر الأوامر وCI

اربط السكربتات وCI بـ YoYoCode قيد التشغيل عبر `yoyo-cli`، واحصل على الردود أو أحداث JSON.

[التوثيق ←](https://ijry.github.io/yoyocode-docs/guide/command-line)

</td>
<td width="50%" valign="middle">

```bash
yoyo-cli -a codex \
  -p "Review the latest commit"

git diff | yoyo-cli -a codex \
  -p "Review this diff"
```

</td>
</tr>
<tr>
<td width="50%" valign="middle">

### الامتدادات

أضف إلى Codeg لوحات وأوامر وسمات وخطافات، أو امنح الوكلاء أدوات جديدة. ثبّتها من مركز الامتدادات أو npm أو GitHub.

[التوثيق ←](https://docs.codeg.app/guide/extensions) · [اكتب امتدادًا ←](https://docs.codeg.app/reference/extensions/) · [دع وكيلًا يكتبها ←](https://docs.codeg.app/reference/extensions/#let-an-agent-write-it)

</td>
<td width="50%" valign="middle">

```bash
codeg-cli extension init my-board \
  --template panel --id acme.my-board
cd my-board
npm install && npm run build
codeg-cli extension dev dist
```

</td>
</tr>
</table>

**ويتضمن أيضًا:**

- **[الحلقة الهندسية الكاملة](https://ijry.github.io/yoyocode-docs/guide/workspace)** — محرر شيفرة وفروق مباشرة و[Git وأشجار العمل](https://ijry.github.io/yoyocode-docs/guide/git) ومحرر دمج بثلاث لوحات وطرفيات وعروض مقسّمة
- **[لوحة المستودع](https://ijry.github.io/yoyocode-docs/guide/repository)** — المشكلات وطلبات السحب والفحوصات وعمليات الدمج لـ GitHub وGitLab وGitea وForgejo؛ ويمكن لأي مشكلة أو طلب سحب أن يتحول إلى مهمة قيد الانتظار
- **[الأتمتة](https://ijry.github.io/yoyocode-docs/guide/automations)** — احفظ مربع الإدخال بإعداداته وشغّله بلا واجهة، وفق جدول cron أو عند الطلب
- **[استخدام الرموز](https://ijry.github.io/yoyocode-docs/guide/token-usage)** — الاتجاهات، ونسبة إصابة التخزين المؤقت، وخريطة حرارية للنشاط، والاستخدام حسب المجلد والوكيل والنموذج والجلسة، وما سيكلّفه ذلك بأسعار API المعلنة
- **[التفريع والتوجيه](https://ijry.github.io/yoyocode-docs/guide/workspace#follow-along-%E2%80%94-the-conversation)** — مع الوكلاء الذين يدعمون ذلك، فرّع محادثة من رد مكتمل، أو أرسل رسالة إلى دورٍ لا يزال قيد التنفيذ
- **[المهارات](https://ijry.github.io/yoyocode-docs/guide/skills) و[MCP](https://ijry.github.io/yoyocode-docs/guide/mcp)** — حزم مهارات لكل وكيل، وفحص MCP المحلي، والبحث في السجل والتثبيت منه
- **[مُنشئ المشروع](https://ijry.github.io/yoyocode-docs/guide/project-boot)** — أنشئ مشروعًا جديدًا بصريًا، مع معاينة حية
- **[الإشعارات](https://ijry.github.io/yoyocode-docs/reference/settings/general#desktop-notifications)** — إشعارات سطح المكتب، وأصوات التنبيه، وزر شريط مهام يومض أو أيقونة Dock تقفز عندما ينتهي دورٌ أو يحتاجك وكيل
- **[اجعله على ذوقك](https://ijry.github.io/yoyocode-docs/reference/settings/appearance)** — اثنتا عشرة سمة يمكنك إعادة تلوينها رمزًا لونيًا تلو الآخر، وخلفيات، واستدارة الزوايا، وعرض المحادثة، وCSS مخصّص، وحيوان أليف على سطح المكتب — بأيٍّ من لغات الواجهة العشر
- **[النسخ الاحتياطي والمزامنة](https://ijry.github.io/yoyocode-docs/reference/settings/system#backup-restore)** — نسخ احتياطية مشفّرة، ومزامنة الإعدادات بين الأجهزة عبر ملف أو خادم WebDAV الخاص بك
- **[مخطط URL](../../docs/url-scheme.md)** — يفتح `yoyocode://session/<id>` محادثةً من تطبيق آخر (سطح المكتب)
- **والمزيد** — يضيف كل إصدار تقريبًا شيئًا جديدًا؛ و[ملاحظات الإصدار](https://github.com/ijry/YoYoCode/releases) هي القائمة الكاملة

## 🤖 الوكلاء المدعومون

يتواصل YoYoCode مع كل وكيل عبر [Agent Client Protocol](https://agentclientprotocol.com)، فيحصل كلٌّ منهم على الواجهة المنظَّمة نفسها. ويأتي بعشرين وكيلاً مدمجًا، يتولّى تثبيت معظمهم وتثبيت إصداراتهم وتحديثهم نيابةً عنك:

<p>
  <a href="https://www.anthropic.com/claude-code"><kbd><img src="../images/agents/claude-code.svg" alt="" width="16" valign="middle" /> Claude Code</kbd></a> &nbsp;
  <a href="https://github.com/openai/codex"><kbd><img src="../images/agents/codex.svg" alt="" width="16" valign="middle" /> Codex</kbd></a> &nbsp;
  <a href="https://github.com/google-gemini/gemini-cli"><kbd><img src="../images/agents/gemini-cli.svg" alt="" width="16" valign="middle" /> Gemini CLI</kbd></a> &nbsp;
  <a href="https://openclaw.ai"><kbd><img src="../images/agents/openclaw.svg" alt="" width="16" valign="middle" /> OpenClaw</kbd></a> &nbsp;
  <a href="https://opencode.ai"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/opencode-dark.svg" /><img src="../images/agents/opencode.svg" alt="" width="16" valign="middle" /></picture> OpenCode</kbd></a> &nbsp;
  <a href="https://cline.bot"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/cline-dark.svg" /><img src="../images/agents/cline.svg" alt="" width="16" valign="middle" /></picture> Cline</kbd></a> &nbsp;
  <a href="https://hermes-agent.nousresearch.com"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/hermes-agent-dark.svg" /><img src="../images/agents/hermes-agent.svg" alt="" width="16" valign="middle" /></picture> Hermes Agent</kbd></a> &nbsp;
  <a href="https://www.codebuddy.ai"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/codebuddy-dark.svg" /><img src="../images/agents/codebuddy.svg" alt="" width="16" valign="middle" /></picture> CodeBuddy</kbd></a> &nbsp;
  <a href="https://www.kimi.com/code"><kbd><img src="../images/agents/kimi-code.svg" alt="" width="16" valign="middle" /> Kimi Code</kbd></a> &nbsp;
  <a href="../agents/minimax-code.md"><kbd><img src="../images/agents/minimax-code.svg" alt="" width="16" valign="middle" /> MiniMax Code</kbd></a> &nbsp;
  <a href="https://pi.dev"><kbd><img src="../images/agents/pi.svg" alt="" width="16" valign="middle" /> Pi</kbd></a> &nbsp;
  <a href="https://x.ai/cli"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/grok-dark.svg" /><img src="../images/agents/grok.svg" alt="" width="16" valign="middle" /></picture> Grok</kbd></a> &nbsp;
  <a href="https://cursor.com/cli"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/cursor-dark.svg" /><img src="../images/agents/cursor.svg" alt="" width="16" valign="middle" /></picture> Cursor</kbd></a> &nbsp;
  <a href="https://deepseek-harness.github.io/deepseek-harness/"><kbd><img src="../images/agents/deepseek-harness.svg" alt="" width="16" valign="middle" /> DeepSeek Harness</kbd></a> &nbsp;
  <a href="https://qoder.com"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/qoder-dark.svg" /><img src="../images/agents/qoder.svg" alt="" width="16" valign="middle" /></picture> Qoder</kbd></a> &nbsp;
  <a href="https://antigravity.google"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/google-antigravity-dark.svg" /><img src="../images/agents/google-antigravity.svg" alt="" width="16" valign="middle" /></picture> Google Antigravity</kbd></a> &nbsp;
  <a href="https://kiro.dev/cli/"><kbd><img src="../images/agents/kiro.svg" alt="" width="16" valign="middle" /> Kiro CLI</kbd></a> &nbsp;
  <a href="../agents/zcode.md"><kbd><img src="../images/agents/zcode.svg" alt="" width="16" valign="middle" /> ZCode</kbd></a> &nbsp;
  <a href="https://docs.trae.cn/cli_about-trae-code-cli-2"><kbd><img src="../images/agents/trae.svg" alt="" width="16" valign="middle" /> TRAE CLI</kbd></a> &nbsp;
  <a href="https://commandcode.ai"><kbd><img src="../images/agents/command-code.svg" alt="" width="16" valign="middle" /> Command Code</kbd></a> &nbsp;
  <a href="https://ijry.github.io/yoyocode-docs/guide/custom-agents"><kbd>+ أي وكيل ACP</kbd></a>
</p>

ليس في القائمة؟ اختر أي وكيل من سجل ACP العام أو الصق ملف distribution JSON الخاص به — فيتولّى YoYoCode تثبيته، ويتحقق من قدرته على الإقلاع، ويعامله كوكيل مدمج. متطلبات التشغيل، وأين يحفظ كل وكيل جلساته: [الوكلاء المدعومون](https://ijry.github.io/yoyocode-docs/guide/supported-agents).

## 📦 التثبيت

**سطح المكتب** — تجد مثبّتات macOS وWindows وLinux في [Releases](https://github.com/ijry/YoYoCode/releases/latest)؛ وخطوات الإعداد في [التثبيت](https://ijry.github.io/yoyocode-docs/getting-started/installation).

**الخادم** — شغّل YoYoCode بلا واجهة وادخل إليه من أي متصفح. على Linux أو macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/ijry/YoYoCode/main/install.sh | bash
CODEG_STATIC_DIR=/usr/local/share/codeg/web yoyocode-server
```

على Windows، في PowerShell:

```powershell
irm https://raw.githubusercontent.com/ijry/YoYoCode/main/install.ps1 | iex
$env:CODEG_STATIC_DIR="$env:LOCALAPPDATA\yoyocode-server\web"; yoyocode-server
```

**Docker** — الخادم نفسه، داخل حاوية واحدة:

```bash
docker run -d -p 18989:18989 -v codeg-data:/data ghcr.io/ijry/YoYoCode:latest
```

في الحالتين، افتح `http://<host>:18989` في المتصفح وأدخل رمز الوصول الذي يطبعه الخادم عند بدء تشغيله (وفي الحاوية يعرضه `docker logs`)، أو عيّن `CODEG_TOKEN` لتختار رمزك بنفسك.

**الهاتف واللوحي** — احصل على تطبيق الجوّال من [getmcode.lingyun.net](https://getmcode.lingyun.net) ثم وجّهه نحو **خدمة الويب** لتطبيق سطح المكتب أو `yoyocode-server` الخاص بك: الرابط والرمز، وانتهى الأمر. خطوات الاقتران في [getmcode.lingyun.net](https://getmcode.lingyun.net).

يغطي [النشر](https://ijry.github.io/yoyocode-docs/getting-started/deployment) استخدام Compose والملفات التنفيذية الجاهزة والبناء من المصدر والتحديث في المكان؛ وتجد متغيرات البيئة في [الإعداد](https://ijry.github.io/yoyocode-docs/getting-started/configuration).

## 🤝 المساهمة

نرحّب بفتح المشكلات وتقديم طلبات السحب. ولبناء YoYoCode بنفسك، ابدأ بـ [التطوير](https://ijry.github.io/yoyocode-docs/reference/development) و[البنية](https://ijry.github.io/yoyocode-docs/reference/architecture).

<a href="https://github.com/ijry/YoYoCode/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=ijry/YoYoCode" alt="المساهمون في YoYoCode" />
</a>

## ⭐ سجل النجوم

<a href="https://www.star-history.com/?repos=ijry%2FYoYoCode&type=date&releases=&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
 </picture>
</a>

## 🙏 شكر وتقدير

- [Agent Client Protocol](https://agentclientprotocol.com) — الأساس الذي يمكّن YoYoCode من الاتصال بكل وكيل يدعمه
- [Superpowers](https://github.com/obra/superpowers) — يُشغِّل وحدة مهارات الخبراء في YoYoCode
- [OfficeCLI](https://github.com/iOfficeAI/OfficeCLI) — يُشغِّل سير عمل مستندات Office في YoYoCode
- [scientific-agent-skills](https://github.com/K-Dense-AI/scientific-agent-skills) — يُشغِّل مهارات البحث العلمي في YoYoCode (مجموعة فرعية مرخّصة بموجب MIT)
- [json-render](https://github.com/vercel-labs/json-render) — يُشغِّل بطاقات «عرض الواجهة» وجداولها ورسومها البيانية في YoYoCode
- [cua-driver](https://github.com/trycua/cua) — يُشغِّل «استخدام الحاسوب» في YoYoCode

## 📜 الترخيص

Apache-2.0. راجع [LICENSE](../../LICENSE).
