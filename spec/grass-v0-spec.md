# مشخصات زبان Grass — نسخه ۰ (پیش‌نویس)

> وضعیت: پیش‌نویس چهارم (ادغام با GRASS_LANGUAGE_SPEC Draft 0.1)، پیش‌نویس سوم (زبان ساده برای کودکان، هوش مصنوعی، GrassHub)؛ (ایزوله‌سازی خطا، تعویض داغ، کامپایلر مرحلهٔ ۰ با Rust) · تاریخ: ۳۰ دسامبر ۲۰۲۶ · پسوند فایل: `.gr` · ابزار: `grass`

## ۱. Grass چیست؟

Grass یک زبان برنامه‌نویسی کامپایلی، سریع، کم‌مصرف و **امن از نظر حافظه بدون Garbage Collector** است. هدفش این است که یک کد را یک بار بنویسید و برای **ویندوز، اندروید، لینوکس، مک** (و در ادامه iOS و وب) به برنامهٔ بومی تبدیل کنید؛ چه سرور باشد، چه پایگاه داده، چه ابزار خط فرمان، چه **بازی، اپلیکیشن یا انیمیشن**.

فرمول طراحی در یک خط:

**سادگی Go + امنیت Rust با دردسر کمتر + کنترل C + قابل‌حمل بودن Java بدون ماشین مجازی + خوانایی Python**

## ۲. اهداف

1. **سرعت در حد C/Rust**: کامپایل پیش از اجرا (AOT) به کد ماشین بومی؛ بدون مفسر و بدون JVM.
2. **مصرف کم منابع**: بدون GC، بدون مکث‌های ناگهانی؛ باینری کوچک (هدف: Hello World زیر ۲۰۰ کیلوبایت).
3. **امنیت حافظه پیش‌فرض**: بدون null، بدون use-after-free، بدون data race؛ همه در زمان کامپایل بررسی می‌شود.
4. **چندسکویی واقعی، بهتر از Java**:
   - Java یک ماشین مجازی (JVM) لازم دارد و روی موبایل و iOS دردسر دارد. Grass برای هر سیستم **کد بومی** می‌سازد.
   - یک لایهٔ گرافیک/UI مشترک (`grass.ui` و `grass.game`) تا یک بازی یا اپ بدون بازنویسی از دسکتاپ به اندروید و iOS برود.
5. **عالی برای سرور و پایگاه داده**: async و actor داخلی، I/O غیرمسدود، کنترل دقیق حافظه.
6. **فول‌استک با یک زبان**: بک‌اند، فرانت‌اند وب، کلاینت دسکتاپ/موبایل و وب‌سرور، همه با Grass و با نوع‌های مشترک.
7. **یک ابزار برای همه‌چیز**: `grass build / run / test / fmt / pkg / serve`.
8. **سازگاری با C**: فراخوانی مستقیم کتابخانه‌های C و صدا زده شدن از C.

### حوزه‌های هدف
برنامه‌نویسی سیستمی · سرور و بک‌اند · اپ دسکتاپ · موبایل · بازی · سیستم‌های نهفته (embedded، فاز آینده) · محاسبات علمی · هوش مصنوعی · شبکه · WebAssembly

### اصول توسعه
1. هر ویژگی بزرگ یک سند طراحی کوتاه دارد.
2. هر ویژگی زبان تست دارد.
3. کارایی اندازه‌گیری می‌شود، نه حدس زده.
4. تضمین‌های امنیتی مستند می‌شوند.
5. سازگاری با نسخه‌های قبل در نظر گرفته می‌شود.
6. هیچ ویژگی‌ای فقط برای تبلیغ یا شمار ویژگی‌ها اضافه نمی‌شود.
7. هر قانون جدید باید برای یک مبتدی در یک جمله قابل توضیح باشد.

## ۳. غیرهدف‌ها (فعلاً نه)

- ماشین مجازی یا بایت‌کد مثل JVM.
- Garbage Collector.
- وراثت کلاسی پیچیده (به جای آن: struct + trait).
- ماکروهای بی‌حد و حصر (فقط `comptime` کنترل‌شده).
- وعدهٔ «مقیاس گوگل» از خود زبان: مقیاس و تحمل خرابی سخت‌افزار کار معماری توزیع‌شده است؛ Grass فقط ابزار خوبی برای ساختنش می‌دهد.

## ۴. درس از زبان‌های دیگر

| زبان | چه چیزی را نگه می‌داریم | چه مشکلی را حل می‌کنیم |
|---|---|---|
| Go | سادگی، کامپایل سریع، goroutine | GC، `if err != nil` تکراری، نبود enum واقعی |
| Rust | ownership، امنیت، صفر هزینه | منحنی یادگیری تند، lifetime annotation زیاد، کامپایل کند |
| C | کنترل کامل، سرعت، ABI | ناامنی حافظه، نبود ماژول و پکیج‌منیجر |
| Java | قابل‌حمل بودن، اکوسیستم | JVM سنگین، مصرف حافظه، شروع کند |
| Python | خوانایی، سرعت توسعه | کندی، نبود تایپ ایستا، GIL |

## ۵. نمونه‌های نحو (Syntax)

### ۵.۱ سلام دنیا

```grass
fn main() {
    print("Hello, Grass!")
}
```

### ۵.۲ متغیر و تابع

```grass
fn add(a: i32, b: i32) -> i32 {
    a + b              // last expression is the return value
}

fn main() {
    let x = 10         // immutable, type inferred
    var total = 0      // mutable
    total += add(x, 5)
    print("total = {total}")
}
```

### ۵.۳ ساختار (struct)، متد و trait

```grass
struct Player {
    name: str
    hp:   i32 = 100    // default value
    pos:  Vec2
}

impl Player {
    fn hit(mut self, dmg: i32) {
        self.hp = max(0, self.hp - dmg)
    }
    fn alive(self) -> bool { self.hp > 0 }
}

trait Drawable {
    fn draw(self, g: mut Canvas)
}

impl Drawable for Player {
    fn draw(self, g: mut Canvas) {
        g.circle(self.pos, 16, color: Green)
    }
}
```

### ۵.۴ enum و تطبیق الگو

```grass
enum Shape {
    Circle(r: f64)
    Rect(w: f64, h: f64)
}

fn area(s: Shape) -> f64 {
    match s {
        Circle(r)  => 3.14159 * r * r
        Rect(w, h) => w * h
    }
}
```

### ۵.۵ مدیریت خطا (بدون استثنا، بدون null)

```grass
fn read_config(path: str) -> Config ! IoError {
    let text = fs.read(path)?          // ? propagates the error
    let cfg  = json.parse(text)? as Config
    cfg
}

fn main() {
    let cfg = read_config("app.json") else |e| {
        print("error: {e}")
        return
    }
    let port = cfg.port ?? 8080        // Option with fallback
}
```

- `T ! E` یعنی «یا T یا خطای E» (مثل Result در Rust ولی کوتاه‌تر).
- `T?` یعنی «شاید T» (Option). null وجود ندارد.

### ۵.۶ هم‌روندی (Concurrency)

```grass
fn main() async {
    // lightweight structured tasks, like goroutines
    let (a, b) = await all(fetch("https://a.com"), fetch("https://b.com"))

    // channel
    let ch = chan[i32](cap: 16)
    spawn {
        for i in 0..10 { ch.send(i) }
        ch.close()
    }
    for v in ch { print(v) }
}

// Actor: private state, messages only
actor Counter {
    var n: i64 = 0
    msg inc() { self.n += 1 }
    msg get() -> i64 { self.n }
}
```

قانون امنیت: فقط داده‌ای که `Send` باشد بین taskها جابه‌جا می‌شود؛ کامپایلر data race را رد می‌کند.

### ۵.۷ سرور HTTP

```grass
use grass.http

fn main() async ! IoError {
    let app = http.Router()
    app.get("/", |req| http.text("Hello from Grass"))
    app.get("/user/:id", |req| {
        let id = req.param("id")?.to_int()?
        http.json({ "id": id, "ok": true })
    })
    app.static("/assets", dir: "./public")
    await http.serve(app, port: 8080, tls: auto)
}
```

هدف بلندمدت: `grass serve` جای nginx را برای سرو فایل، reverse proxy و TLS خودکار بگیرد.

### ۵.۸ بازی چندسکویی (همین کد روی ویندوز، مک، لینوکس، اندروید)

```grass
use grass.game

struct World { player: Player, t: f32 }

impl game.App for World {
    fn update(mut self, dt: f32, input: Input) {
        self.t += dt
        self.player.pos += input.axis() * 200.0 * dt   // keyboard, gamepad or touch
    }
    fn draw(self, g: mut Canvas) {
        g.clear(Black)
        self.player.draw(g)
    }
}

fn main() {
    game.run(World { player: Player{ name: "Zhupan", pos: Vec2(0,0) }, t: 0 },
             title: "My Grass Game", size: (1280, 720))
}
```

`input.axis()` روی دسکتاپ از کیبورد/دسته و روی موبایل از لمس یا جوی‌استیک مجازی می‌خواند؛ برنامه‌نویس دو نسخه نمی‌نویسد.

### ۵.۹ اپ و انیمیشن

```grass
use grass.ui

fn main() {
    ui.run(App)
}

component App {
    state count: i32 = 0
    view {
        Column(gap: 12) {
            Text("Clicks: {count}").size(24)
            Button("Tap") { count += 1 }
                .animate(scale: 1.1, on: press, ease: spring)
        }
    }
}
```

### ۵.۱۰ فول‌استک: بک‌اند + فرانت‌اند + کلاینت در یک پروژه

یک نوع داده یک بار تعریف می‌شود و هم سرور، هم سایت (WASM) و هم اپ موبایل از همان استفاده می‌کنند؛ دیگر لازم نیست API را دو بار در دو زبان (مثلاً Go و JavaScript) تعریف کنید.

```grass
// shared/api.gr: shared by server, web and mobile
struct Todo { id: u64, title: str, done: bool }

service TodoApi {
    fn list() -> Vec[Todo]
    fn add(title: str) -> Todo ! ApiError
}
```

```grass
// server/main.gr: backend (native binary on Linux)
use grass.http
use shared.api

impl TodoApi for Server {
    fn list(self) -> Vec[Todo] { self.db.all("todos") }
    fn add(mut self, title: str) -> Todo ! ApiError {
        self.db.insert("todos", Todo{ id: next_id(), title, done: false })
    }
}

fn main() async ! IoError {
    let app = http.Router()
    app.mount("/api", Server.new())      // typed RPC + JSON/REST, auto-generated
    app.static("/", dir: "./web/dist")   // serves the compiled frontend
    await http.serve(app, port: 443, tls: auto)
}
```

```grass
// web/app.gr: frontend, compiled to WASM (no JavaScript written by hand)
use grass.ui
use shared.api

component TodoPage {
    state items: Vec[Todo] = []
    state input: String = ""
    on_mount async { items = await TodoApi.client().list() }
    view {
        Column {
            for t in items { Text(t.title).strike(t.done) }
            TextField(bind: input)
            Button("Add") async { items.push(await TodoApi.client().add(input)?) }
        }
    }
}
```

همان `TodoPage` با `grass build --target android` یا `--target windows` به اپ بومی تبدیل می‌شود.

| لایه | Grass چه می‌دهد | جایگزین چه چیزی |
|---|---|---|
| بک‌اند | `grass.http`، `grass.db`، async، actor | Go / Node.js / Java Spring |
| فرانت‌اند وب | `grass.ui` → WASM + DOM/WebGPU، SSR اختیاری | React / JavaScript / TypeScript |
| کلاینت دسکتاپ و موبایل | همان `grass.ui` → اپ بومی | Electron / Flutter / React Native |
| ارتباط کلاینت-سرور | `service` با نوع مشترک، RPC و REST خودکار | OpenAPI + کد تکراری |
| وب‌سرور | `grass serve`: فایل استاتیک، reverse proxy، TLS خودکار | nginx |
| پکیج‌ها | `grass pkg` | npm / pip |

## ۶. مدل حافظه

1. **مالکیت (ownership)**: هر مقدار یک صاحب دارد؛ با تمام شدن محدوده آزاد می‌شود. بدون GC، بدون مکث.
2. **قرض‌گیری با استنتاج**: `x` (فقط‌خواندنی) و `mut x` (تغییرپذیر). کامپایلر lifetimeها را خودش استنتاج می‌کند؛ annotation دستی فقط در موارد نادر (هدف: کمتر از ۵٪ امضاها در مقایسه با Rust).
3. **پیش‌فرض‌های ساده**: انواع کوچک (اعداد، `Vec2`، struct زیر ۳۲ بایت بدون منبع) خودکار کپی می‌شوند؛ بقیه جابه‌جا (move).
4. **Arena / Region** اختیاری برای سرور و بازی: همهٔ تخصیص‌های یک درخواست HTTP یا یک فریم بازی یکجا آزاد می‌شوند.

```grass
arena frame {
    let particles = Vec[Particle].with_capacity(10_000)   // allocated in the arena
    simulate(mut particles)
}   // everything freed at once
```

5. **شمارش ارجاع صریح** فقط وقتی لازم است: `Rc[T]` و `Arc[T]`.
6. **کد ناامن** فقط داخل بلوک `unsafe { }` و برای FFI یا کارهای خیلی سطح‌پایین؛ قابل جست‌وجو و ممیزی.

## ۶.۵ ایزوله‌سازی خطا و تعویض داغ ماژول (Hot-Swap)

هدف: یک باگ هرگز کل برنامه یا سرویس را پایین نیاورد.

**لایهٔ ۱ — کامپایلر سخت‌گیر**: کدی که احتمال باگ دارد کامپایل نمی‌شود: متغیر تغییرناپذیر پیش‌فرض، مسیر بدون return، نوع ناسازگار، فیلد جاافتاده، null، data race، و استفاده از حافظهٔ آزادشده همه خطای کامپایل‌اند (نمونهٔ این بررسی‌ها از همین حالا در کامپایلر مرحلهٔ ۰ کار می‌کند).

**لایهٔ ۲ — ماژول‌های ایزوله با ناظر (supervisor)**: هر `module` یک واحد مستقل با `interface` نوع‌دار است؛ حافظه و وضعیت خودش را دارد و فقط از راه پیام/رابط با بقیه حرف می‌زند. اگر panic کند، از حد زمان یا حافظه بگذرد، یا health check را رد کند، ناظر **فقط همان ماژول** را غیرفعال یا دوباره راه‌اندازی می‌کند و درخواست‌ها به `fallback` می‌روند؛ بقیهٔ سرویس کار می‌کند.

```grass
interface Payments v1 {
    fn charge(user: u64, cents: i64) -> Receipt ! PayError
}

module StripePayments implements Payments v1 {
    limits { memory: 64.mb, timeout: 2.s }
    fn charge(user: u64, cents: i64) -> Receipt ! PayError { ... }
}

supervisor App {
    run StripePayments  restart: 3 per 1.min  else disable
    fallback Payments = QueuePayments   // used while the module is disabled
}
```

**لایهٔ ۳ — تعویض داغ**: همان ماژول را جدا بازنویسی و جدا کامپایل می‌کنید (`grass build --module payments`) و فایل `.grm` را کنار سرویس می‌گذارید یا `grass swap payments payments-v1.1.grm` می‌زنید. سرویس امضا و سازگاری رابط (`Payments v1`) را بررسی می‌کند، ماژول جدید را بارگذاری می‌کند، درخواست‌های در حال اجرا را تمام می‌کند و سپس جایگزین می‌کند؛ بدون خاموش شدن. اگر نسخهٔ جدید هم خطا داد، خودکار به نسخهٔ قبلی برمی‌گردد (rollback).

**سفارشی‌سازی کاربر**: همین سازوکار یعنی کاربر یا تیم می‌تواند ماژول دلخواه خودش (افزونه، تم، منطق کسب‌وکار) را بدون دست زدن به هستهٔ برنامه جایگزین کند؛ با مجوزهای محدود (`permissions { net: no, fs: "./data" }`) تا افزونه نتواند به بقیهٔ سیستم آسیب بزند.

## ۷. سیستم نوع

- **ایستا و قوی** با استنتاج محلی.
- نام‌های ساده: `int` (= `i64`) و `float` (= `f64`) برای مبتدی‌ها.
- اعداد: `i8..i64`، `u8..u64`، `f32`، `f64`، `isize/usize`؛ سرریز عدد صحیح در حالت debug خطا و در release قابل انتخاب (`wrap`/`checked`/`sat`).
- `bool`، `char` (یونیکد)، `str` (UTF-8 تغییرناپذیر)، `String`، `[T; N]`، `Vec[T]`، `Map[K,V]`، `Set[T]`، تاپل.
- برنامه‌نویسی شیءگرا (struct + trait) و تابعی (closure، تابع به‌عنوان مقدار، داده‌های تغییرناپذیر).
- `struct`، `enum` با داده، `trait`، جنریک: `fn max[T: Ord](a: T, b: T) -> T`.
- `T?` (Option) و `T ! E` (Result)؛ null وجود ندارد.
- `comptime`: اجرای کد در زمان کامپایل برای جنریک و تولید کد (به جای ماکروهای خطرناک).
- SIMD و انواع برداری داخلی (`f32x4`, `Vec2/3/4`, `Mat4`) برای بازی و فشرده‌سازی.

## ۸. ابزار و زنجیرهٔ ساخت

یک باینری به نام `grass`:

| دستور | کار |
|---|---|
| `grass new app` | ساخت پروژه |
| `grass run` | کامپایل و اجرا |
| `grass build --target android-arm64` | ساخت برای سکوی دیگر |
| `grass test` | اجرای تست‌ها |
| `grass fmt` | قالب‌بندی استاندارد |
| `grass pkg add http` | مدیریت پکیج (جایگزین npm/pip/cargo) |
| `grass serve ./site` | وب‌سرور داخلی |
| `grass doc` | ساخت مستندات |

فایل پروژه `grass.toml`؛ قفل نسخه‌ها `grass.lock`؛ پکیج‌ها امضاشده و با هش محتوا.

### معماری کامپایلر

```
.gr → Lexer → Parser → AST → تحلیل معنایی → بررسی نوع و مالکیت → Grass IR → بهینه‌سازی
    → Backend:
        فاز ۱: تولید C  (همهٔ سکوها با clang/gcc/MSVC/NDK)
        فاز ۲: LLVM    (بهینه‌سازی بهتر، WASM)
        بعدها: MLIR برای بهینه‌سازی پیشرفته (هوش مصنوعی، محاسبات علمی)
        فاز ۳: backend سریع خودی برای حالت debug
```

شروع از اسمبلی خام ممکن است ولی کار را سال‌ها کند می‌کند؛ تولید C در فاز اول یعنی از روز اول روی همهٔ سکوها اجرا می‌شویم.

## ۹. سکوهای هدف

| سکو | معماری | فاز | خروجی |
|---|---|---|---|
| لینوکس | x86-64, ARM64 | ۱ | باینری ELF |
| ویندوز | x86-64, ARM64 | ۱ | `.exe` |
| مک | ARM64, x86-64 | ۱ | باینری / `.app` |
| اندروید | ARM64, x86-64 | ۲ | `.apk` / `.aab` (NDK) |
| وب | WASM | ۲ | `.wasm` + WebGPU |
| iOS | ARM64 | ۳ | `.ipa` (نیاز به Xcode روی مک) |
| RISC-V | RV64 | ۳ | باینری |

لایهٔ گرافیک: `grass.gfx` روی Vulkan (ویندوز/لینوکس/اندروید)، Metal (مک/iOS)، WebGPU (وب)، با SDL برای پنجره، ورودی و صدا. `grass.game` و `grass.ui` روی همین لایه ساخته می‌شوند تا بازی، اپ و انیمیشن یک‌بار نوشته و همه‌جا اجرا شوند.

## ۱۰. کتابخانهٔ استاندارد (هستهٔ اولیه)

`core` (انواع پایه) · `mem` · `fs` · `io` · `net` · `http` · `json` · `time` · `sync`/`chan` · `crypto` · `compress` (شامل موتور HFZ) · `db` (کلید-مقدار داخلی) · `gfx` · `ui` · `game` · `audio` · `ffi`

## ۱۱. اولین برنامهٔ واقعی: HFZ

موتور فشرده‌سازی HFZ (نمونهٔ پایتون `hfz2.py`: حذف تکرار با CDC + دروازهٔ آنتروپی + zstd جریانی) اولین پروژهٔ جدی Grass است، چون همزمان سرعت، کار با بایت، SIMD، I/O جریانی و فراخوانی C (zstd) را آزمایش می‌کند.

## ۱۲. Grass به زبان ساده: همهٔ قوانین برای یک بچهٔ دبستانی

قانون طلایی طراحی: **اگر یک بچهٔ ۱۰ ساله نتواند یک قانون را در یک جمله بفهمد، آن قانون در Grass نیست.** ویژگی‌های پیشرفته (مالکیت، arena، unsafe) هستند ولی تا وقتی لازم نباشند دیده نمی‌شوند؛ کامپایلر خودش آن‌ها را حدس می‌زند.

**۱. برنامه از `main` شروع می‌شود.**
```grass
fn main() {
    print("Hi!")
}
```

**۲. `let` یعنی جعبه‌ای که درش قفل است؛ `var` یعنی جعبه‌ای که می‌شود عوضش کرد.**
```grass
let name = "Sara"     // cannot change
var score = 0         // can change
score += 10
```

**۳. هر چیز یک نوع دارد:** عدد (`int`)، عدد اعشاری (`float`)، متن (`str`)، درست/غلط (`bool`). لازم نیست بنویسی؛ Grass خودش می‌فهمد.

**۴. `if` یعنی «اگر».**
```grass
if score > 50 {
    print("You win!")
} else {
    print("Try again")
}
```

**۵. `for` و `while` یعنی «تکرار کن».**
```grass
for i in 1..4 {
    print("Jump {i}")
}
```

**۶. `fn` یعنی «یک کار با اسم».** ورودی می‌گیرد و می‌تواند جواب برگرداند.
```grass
fn double(n: int) -> int {
    n * 2
}
```

**۷. `struct` یعنی «یک چیز با چند ویژگی»** (مثل کارت شخصیت بازی).
```grass
struct Cat {
    name: str
    lives: int = 9
}
```

**۸. متد یعنی «کاری که آن چیز بلد است».** اگر قرار است خودش را عوض کند، `mut self` می‌نویسیم.
```grass
impl Cat {
    fn meow(self) { print("{self.name}: Meow!") }
    fn lose_life(mut self) { self.lives -= 1 }
}
```

**۹. `enum` یعنی «یکی از چند حالت»، و `match` یعنی «برای هر حالت چه کنم».**
```grass
enum Weather { Sunny, Rainy, Snowy }

match today {
    Sunny => print("Play outside")
    Rainy => print("Take an umbrella")
    Snowy => print("Build a snowman")
}
```

**۱۰. چیزی که شاید نباشد `?` دارد؛ کاری که شاید خراب شود `!` دارد.** Grass مجبورت می‌کند فکرش را بکنی، پس برنامه یکهو نمی‌ترکد.
```grass
let age: int? = ask_age()          // maybe empty
let file = fs.read("save.txt") else {
    print("No saved game yet")
    return
}
```

**۱۱. `use` یعنی «جعبه‌ابزار بیاور».** `use game`، `use ui`، `use web`، `use ai`.

**۱۲. `spawn` یعنی «این کار را هم‌زمان انجام بده».** Grass نمی‌گذارد دو کار هم‌زمان یک چیز را خراب کنند.

همین ۱۲ قانون برای ساخت بازی، اپ و سایت کافی است. اولین بازی:

```grass
use game

fn main() {
    var x = 100.0
    game.run(|g| {
        if g.key("right") { x += 5 }
        if g.key("left")  { x -= 5 }
        g.clear(Sky)
        g.circle(x, 200, 30, Yellow)   // you are the sun!
    })
}
```

**پیام‌های خطای مهربان (فارسی و انگلیسی):** به جای پیام‌های رمزی، کامپایلر می‌گوید چه شد و چطور درستش کنی:

```
error at line 3: you tried to change 'name', but it was made with 'let'.
fix: write 'var name = ...' if it should change.
```

## ۱۳. Grass برای هوش مصنوعی و مدل‌های زبانی (LLM)

Grass طوری طراحی می‌شود که مدل‌هایی مثل من بتوانند **سریع، درست و بدون حدس** با آن کد بنویسند:

1. **یک راه برای هر کار**: نحو کوچک و قابل پیش‌بینی؛ کد تولیدشده توسط هوش مصنوعی کمتر خطا دارد.
2. **خطاهای ساخت‌یافته**: `grass check --json` خطاها را با محل دقیق و پیشنهاد اصلاح برمی‌گرداند تا مدل خودش را اصلاح کند.
3. **سرور زبان برای عامل‌ها**: `grass mcp` یک سرور MCP داخلی است: خواندن کد، اجرای تست، کامپایل و تعویض داغ ماژول از طریق ابزار.
4. **قراردادها داخل کد**: `requires`/`ensures` و تست کنار تابع؛ مدل و انسان هر دو می‌فهمند تابع قرار است چه کند.
5. **کتابخانهٔ `grass.ai`** برای خواندن، نوشتن، شنیدن و دیدن **به‌صورت جریانی (streaming)**:

```grass
use ai

fn main() async {
    let model = ai.load("local:llama-3b.gguf", device: auto)   // CPU, GPU or NPU
    let mic   = ai.mic(stream: true)
    let cam   = ai.camera(fps: 30)

    for chunk in ai.listen(mic) {            // speech to text, live
        let frame = cam.latest()             // what the camera sees now
        let reply = model.ask(chunk.text, image: frame, stream: true)
        for token in reply {
            ai.speak(token)                  // text to speech, token by token
        }
    }
}
```

- بدون GC یعنی هیچ مکث ناگهانی وسط صدا و تصویر؛ بافرهای صفر-کپی بین میکروفون، دوربین، GPU و مدل.
- اجرای مدل محلی (روی همان دستگاه، حتی گوشی) یا ابری با یک رابط.
- واقع‌بینانه: Grass تأخیر خود برنامه را تا حد میکروثانیه پایین می‌آورد، ولی سرعت پاسخ نهایی به سخت‌افزار و اندازهٔ مدل هم بستگی دارد.

## ۱۴. GrassHub: جایگزین GitHub، ساخته‌شده با Grass

یک سیستم میزبانی کد سریع و خودمیزبان، و بزرگ‌ترین برنامهٔ نمونهٔ Grass:

| بخش | کار |
|---|---|
| `grass vcs` | کنترل نسخه سازگار با git (clone/push از git معمولی) ولی سریع‌تر برای فایل‌های بزرگ با حذف تکرار HFZ |
| GrassHub Server | مخزن، issue، pull request، code review، wiki؛ یک باینری کوچک بدون پایگاه دادهٔ جدا |
| CI داخلی | ساخت و تست برای همهٔ سکوها (ویندوز، اندروید، لینوکس، مک، وب) |
| مخزن پکیج | همان `grass pkg`؛ پکیج‌های امضاشده |
| عامل هوش مصنوعی | بررسی خودکار PR، پیشنهاد رفع باگ، ساخت ماژول جایگزین و تعویض داغ |
| ایزوله‌سازی | هر بخش (issue، CI، جست‌وجو) یک `module` جدا؛ خرابی یکی بقیه را نمی‌خواباند |

## ۱۵. نقشهٔ راه

| فاز | هدف | خروجی |
|---|---|---|
| ۰ | مشخصات v0 (همین سند) | سند |
| ۱ | کامپایلر نمونه: lexer، parser، تایپ‌چکر ساده، تولید C | `hello.gr`، تابع، struct، enum، match اجرا شود |
| ۲ | مالکیت و قرض‌گیری، خطا (`!`, `?`)، جنریک | برنامهٔ امن بدون GC |
| ۳ | stdlib پایه + FFI با C + `grass pkg` | HFZ نسخهٔ Grass با zstd |
| ۴ | async، کانال، actor، `grass.http`، module/supervisor و hot-swap | سرور HTTP که با باگ یک ماژول نمی‌خوابد |
| ۵ | `grass.gfx` + `grass.game` روی دسکتاپ | بازی کوچک روی ویندوز/لینوکس/مک |
| ۶ | اندروید و WASM | همان بازی روی موبایل و مرورگر |
| ۷ | `grass.ui` و انیمیشن، `service` فول‌استک، فرانت‌اند WASM، iOS | سایت + اپ موبایل + سرور با یک کد |
| ۸ | backend LLVM، `grass serve`، `grass.ai` جریانی، `grass mcp` | نسخهٔ ۱.۰ |
| ۹ | GrassHub و `grass vcs` | جایگزین GitHub، ساخته‌شده با Grass |

## ۱۶. تصمیم‌های باز

1. تصمیم گرفته شد: کامپایلر اصلی کاملاً با خود Grass نوشته می‌شود؛ فقط یک کامپایلر یکبارمصرف مرحلهٔ ۰ (grass0) با Rust برای راه‌اندازی اولیه.
2. نحو بلوک: آکولاد `{}` (فعلی) یا تورفتگی مثل Python؟
3. کلیدواژه‌ها انگلیسی بمانند؛ رشته‌ها و شناسه‌ها یونیکد (فارسی مجاز).
