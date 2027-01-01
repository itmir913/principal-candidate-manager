#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

use principal_candidate_manager::{db, handlers, middleware};
use principal_candidate_manager::paths::{CONFIG_FILENAME, DATA_DIR_NAME, DB_FILENAME};
use principal_candidate_manager::state::AppState;

use axum::{
    middleware as axum_middleware,
    routing::{delete, get, post, put},
    Router,
};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

// 릴리스 빌드: frontend/dist/ 를 바이너리에 내장
#[cfg(not(feature = "dev"))]
mod frontend {
    use rust_embed::Embed;

    #[derive(Embed)]
    #[folder = "frontend/dist/"]
    pub struct Assets;
}

// Win32 메시지 펌프 + 다이얼로그 (릴리스 빌드 전용)
#[cfg(all(target_os = "windows", not(feature = "dev")))]
mod win32 {
    #[repr(C)]
    pub struct MSG {
        pub hwnd: isize,
        pub message: u32,
        pub w_param: usize,
        pub l_param: isize,
        pub time: u32,
        pub pt_x: i32,
        pub pt_y: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn GetMessageW(
            lpmsg: *mut MSG,
            hwnd: isize,
            wmsgfiltermin: u32,
            wmsgfiltermax: u32,
        ) -> i32;
        pub fn TranslateMessage(lpmsg: *const MSG) -> i32;
        pub fn DispatchMessageW(lpmsg: *const MSG) -> isize;
        pub fn MessageBoxW(
            hwnd: isize,
            text: *const u16,
            caption: *const u16,
            utype: u32,
        ) -> i32;
    }
}

#[cfg(all(target_os = "windows", not(feature = "dev")))]
fn show_error_dialog(title: &str, message: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    let title_w: Vec<u16> = OsStr::new(title).encode_wide().chain(std::iter::once(0)).collect();
    let msg_w: Vec<u16> = OsStr::new(message).encode_wide().chain(std::iter::once(0)).collect();
    unsafe {
        win32::MessageBoxW(0, msg_w.as_ptr(), title_w.as_ptr(), 0x10 /* MB_ICONERROR */);
    }
}

const DEFAULT_PORT: u16 = 8080;

/// 현재 시스템에서 LAN 라우팅에 사용될 IPv4 주소를 감지한다.
/// UdpSocket을 이용해 실제 패킷 없이 로컬 바인딩 주소를 얻는 방식으로,
/// loopback·VPN 어댑터보다 실제 LAN 인터페이스가 우선 선택된다.
fn detect_lan_ip() -> String {
    use std::net::UdpSocket;
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

#[derive(Serialize, Deserialize)]
struct Config {
    port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Config { port: DEFAULT_PORT }
    }
}

/// exe 옆 pcm/ 서브폴더를 데이터 디렉토리로 준비한다 (없으면 생성).
/// 경로 취득·생성 실패 시 Err — CWD 상대 경로로 폴백하면 자동시작 시
/// 데이터가 엉뚱한 위치(System32 등)에 조용히 생성되므로 즉시 실패한다.
fn data_dir() -> anyhow::Result<std::path::PathBuf> {
    let exe = std::env::current_exe()?;
    let dir = exe
        .parent()
        .ok_or_else(|| {
            anyhow::anyhow!("실행 파일 경로에 상위 디렉토리가 없습니다: {}", exe.display())
        })?
        .join(DATA_DIR_NAME);
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// 종료 직전 SQLite를 `data.db` 하나로 완결된 상태로 만든다.
///
/// `std::process::exit`는 Drop을 실행하지 않아 `sqlite3_close()`가 호출되지
/// 않는다. WAL 모드에서 그대로 종료하면 커밋된 데이터가 `data.db-wal`에 남은
/// 채 프로세스가 사라진다. 데이터 자체가 유실되지는 않지만(다음 실행 시 WAL을
/// 재생한다) **사용자가 `data.db`만 복사해 백업하면 그 데이터가 빠진다.**
/// TRUNCATE 체크포인트로 WAL 내용을 본 파일에 반영한 뒤 풀을 닫는다.
///
/// 응답이 오래 걸리는 요청 때문에 트레이 `종료`가 멈춘 것처럼 보이면 안 되므로
/// 제한 시간을 두고, 초과하면 로그만 남기고 그대로 종료한다.
#[cfg(all(target_os = "windows", not(feature = "dev")))]
fn shutdown_db(rt: &tokio::runtime::Handle, pool: &sqlx::SqlitePool) {
    const SHUTDOWN_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

    let outcome = rt.block_on(async {
        tokio::time::timeout(SHUTDOWN_TIMEOUT, async {
            sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
                .execute(pool)
                .await
                .map_err(|e| e.to_string())?;
            pool.close().await;
            Ok::<(), String>(())
        })
        .await
    });

    match outcome {
        Ok(Ok(())) => tracing::info!("database closed cleanly"),
        Ok(Err(e)) => tracing::error!(
            "종료 시 WAL 체크포인트 실패 — data.db-wal이 남습니다 \
             (데이터는 다음 실행 시 복구되지만, 지금 data.db만 복사하면 최근 내용이 빠집니다): {}",
            e
        ),
        Err(_) => tracing::error!(
            "종료 시 데이터베이스 정리가 {}초 안에 끝나지 않아 건너뜁니다 — data.db-wal이 남습니다 \
             (데이터는 다음 실행 시 복구되지만, 지금 data.db만 복사하면 최근 내용이 빠집니다)",
            SHUTDOWN_TIMEOUT.as_secs()
        ),
    }
}

/// 콘솔 + 파일(일별 롤링, `pcm/logs/pcm.yyyy-MM-dd.log`) 이중 로깅을 초기화한다.
///
/// release 빌드는 `windows_subsystem = "windows"`라 콘솔이 없어 stdout 로그가
/// 소멸되므로 파일 로깅이 실질적인 진단 창구다. 로그 디렉토리 생성에 실패해도
/// 서버 기동 자체를 막으면 안 되므로, 그 경우 콘솔 로그만으로 폴백한다.
/// 반환된 guard는 non-blocking writer가 살아있는 동안 유지되어야 한다 —
/// drop되면 이후 파일 로그가 flush되지 않는다.
fn init_logging(data_dir: &std::path::Path) -> Option<tracing_appender::non_blocking::WorkerGuard> {
    let logs_dir = data_dir.join("logs");
    let file_appender = std::fs::create_dir_all(&logs_dir)
        .map_err(|e| e.to_string())
        .and_then(|()| {
            tracing_appender::rolling::Builder::new()
                .rotation(tracing_appender::rolling::Rotation::DAILY)
                .filename_prefix("pcm")
                .filename_suffix("log")
                .build(&logs_dir)
                .map_err(|e| e.to_string())
        });

    match file_appender {
        Ok(file_appender) => {
            let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
            tracing_subscriber::registry()
                .with(
                    tracing_subscriber::EnvFilter::try_from_default_env()
                        .unwrap_or_else(|_| "info".into()),
                )
                .with(tracing_subscriber::fmt::layer())
                .with(tracing_subscriber::fmt::layer().with_writer(non_blocking).with_ansi(false))
                .init();
            Some(guard)
        }
        Err(e) => {
            tracing_subscriber::registry()
                .with(
                    tracing_subscriber::EnvFilter::try_from_default_env()
                        .unwrap_or_else(|_| "info".into()),
                )
                .with(tracing_subscriber::fmt::layer())
                .init();
            tracing::warn!("파일 로깅 초기화 실패 ({}), 콘솔 로그만 사용", e);
            None
        }
    }
}

/// 데이터 디렉토리의 config.json을 읽는다.
/// 파일이 없으면 기본값으로 생성한다.
/// 파싱에 실패하면 경고 로그 후 기본값을 반환한다.
fn load_config(data_dir: &std::path::Path) -> Config {
    let config_path = data_dir.join(CONFIG_FILENAME);

    match std::fs::read_to_string(&config_path) {
        Ok(contents) => match serde_json::from_str::<Config>(&contents) {
            Ok(cfg) => {
                tracing::info!("config loaded: port={}", cfg.port);
                cfg
            }
            Err(e) => {
                tracing::warn!(
                    "config.json 파싱 실패 ({}), 기본값 사용: port={}",
                    e,
                    DEFAULT_PORT
                );
                Config::default()
            }
        },
        Err(_) => {
            let default_cfg = Config::default();
            if let Ok(json) = serde_json::to_string_pretty(&default_cfg) {
                if let Err(e) = std::fs::write(&config_path, json) {
                    tracing::warn!("config.json 생성 실패: {}", e);
                } else {
                    tracing::info!("config.json 생성됨: {:?}", config_path);
                }
            }
            default_cfg
        }
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// 자동 실행 설정 (app_configs 테이블 + Windows 레지스트리)
// ──────────────────────────────────────────────────────────────────────────────

#[cfg(all(target_os = "windows", not(feature = "dev")))]
const AUTOSTART_KEY: &str = "autostart_enabled";
#[cfg(all(target_os = "windows", not(feature = "dev")))]
const AUTOSTART_REG_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// DB에서 자동 실행 설정을 읽는다. 행 없음 = 최초 실행 → 기본값 true(활성화).
/// DB 오류는 Err로 전파 — 호출자는 이 경우 레지스트리를 변경하지 않는다.
#[cfg(all(target_os = "windows", not(feature = "dev")))]
async fn get_autostart(db: &sqlx::SqlitePool) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query_scalar::<_, String>(
        "SELECT value FROM app_configs WHERE key = ?",
    )
    .bind(AUTOSTART_KEY)
    .fetch_optional(db)
    .await?
    .map(|v| v == "1")
    .unwrap_or(true)) // 행 없음(미설정)만 기본값: 활성화
}

#[cfg(all(target_os = "windows", not(feature = "dev")))]
async fn save_autostart(db: &sqlx::SqlitePool, enabled: bool) {
    let value = if enabled { "1" } else { "0" };
    if let Err(e) = sqlx::query(
        "INSERT OR REPLACE INTO app_configs (key, value) VALUES (?, ?)",
    )
    .bind(AUTOSTART_KEY)
    .bind(value)
    .execute(db)
    .await
    {
        tracing::warn!("자동 실행 설정 저장 실패 (재시작 시 이전 값으로 복원됨): {}", e);
    }
}

#[cfg(all(target_os = "windows", not(feature = "dev")))]
fn autostart_registry_set(exe_path: &str) {
    use winreg::{enums::*, RegKey};
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    // 실제로 하는 일은 값 읽기(레거시 판정)·쓰기·삭제뿐이다. KEY_ALL_ACCESS 를 요구하면
    // Run 키 ACL 이 좁혀진 관리 PC 에서 키 열기부터 ACCESS_DENIED 가 된다.
    match hkcu.open_subkey_with_flags(AUTOSTART_REG_PATH, KEY_QUERY_VALUE | KEY_SET_VALUE) {
        Ok(key) => {
            let name = principal_candidate_manager::paths::autostart_value_name(exe_path);
            if let Err(e) = key.set_value(&name, &exe_path) {
                tracing::warn!("자동 실행 레지스트리 등록 실패: {}", e);
                return;
            }
            cleanup_legacy_autostart(&key, exe_path);
        }
        Err(e) => tracing::warn!("자동 실행 레지스트리 키 열기 실패: {}", e),
    }
}

/// 0.2.14 이전이 쓰던 고정 이름 `PCM` 항목을 정리한다 (이슈 #30).
///
/// **이 exe를 가리킬 때만 지운다.** 두 인스턴스를 쓰던 사용자의 레지스트리에는 마지막에
/// 켠 인스턴스의 경로가 `PCM`에 남아 있는데, 그게 다른 exe라면 그 인스턴스가 아직 이관되지
/// 않은 것이다. 남의 등록을 지우면 그 프로그램의 자동 실행이 조용히 사라진다 —
/// 각 인스턴스가 자기 것을 만나면 자기 손으로 이관한다.
#[cfg(all(target_os = "windows", not(feature = "dev")))]
fn cleanup_legacy_autostart(key: &winreg::RegKey, exe_path: &str) {
    use principal_candidate_manager::paths::LEGACY_AUTOSTART_VALUE_NAME;

    let legacy_path = match key.get_value::<String, _>(LEGACY_AUTOSTART_VALUE_NAME) {
        Ok(path) => path,
        // 값 없음이 정상이다 — 이미 이관됐거나 처음부터 자동 실행을 안 켠 설치본.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
        // 그 밖의 오류(예: 누군가 PCM 값을 문자열이 아닌 타입으로 만들어 둔 경우)는
        // "항목 없음"과 구별되지 않은 채 넘어가면 안 된다. 정리를 못 했으므로 옛 항목이
        // 남아 부팅 때 같은 exe 가 두 번 실행되고, 두 번째는 포트 충돌로 실패한다.
        Err(e) => {
            tracing::warn!("레거시 자동 실행 항목을 읽지 못해 정리를 건너뛴다: {}", e);
            return;
        }
    };

    // 경로 비교는 data_dir·해시와 같은 기준으로 정규화한다
    let same = principal_candidate_manager::paths::autostart_value_name(&legacy_path)
        == principal_candidate_manager::paths::autostart_value_name(exe_path);
    if !same {
        tracing::info!("레거시 자동 실행 항목이 다른 인스턴스({})를 가리켜 두었다", legacy_path);
        return;
    }

    match key.delete_value(LEGACY_AUTOSTART_VALUE_NAME) {
        Ok(()) => tracing::info!("레거시 자동 실행 항목(PCM)을 인스턴스별 이름으로 이관했다"),
        Err(e) => tracing::warn!("레거시 자동 실행 항목 정리 실패: {}", e),
    }
}

#[cfg(all(target_os = "windows", not(feature = "dev")))]
fn autostart_registry_remove(exe_path: &str) {
    use winreg::{enums::*, RegKey};
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    // 실제로 하는 일은 값 읽기(레거시 판정)·쓰기·삭제뿐이다. KEY_ALL_ACCESS 를 요구하면
    // Run 키 ACL 이 좁혀진 관리 PC 에서 키 열기부터 ACCESS_DENIED 가 된다.
    match hkcu.open_subkey_with_flags(AUTOSTART_REG_PATH, KEY_QUERY_VALUE | KEY_SET_VALUE) {
        Ok(key) => {
            let name = principal_candidate_manager::paths::autostart_value_name(exe_path);
            if let Err(e) = key.delete_value(&name) {
                // 값이 원래 없던 경우(NotFound)는 정상 — 이미 해제된 상태
                if e.kind() != std::io::ErrorKind::NotFound {
                    tracing::warn!("자동 실행 레지스트리 해제 실패: {}", e);
                }
            }
            // 해제할 때도 이 exe를 가리키는 레거시 항목은 함께 걷어낸다 —
            // 남겨두면 껐는데도 부팅 시 실행된다
            cleanup_legacy_autostart(&key, exe_path);
        }
        Err(e) => tracing::warn!("자동 실행 레지스트리 키 열기 실패: {}", e),
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// dev 빌드, 그리고 Windows 가 아닌 곳: 콘솔 실행 (tokio::main)
// ──────────────────────────────────────────────────────────────────────────────

#[cfg(any(feature = "dev", not(target_os = "windows")))]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let data_dir = data_dir()?;
    let _log_guard = init_logging(&data_dir);

    let config = load_config(&data_dir);
    let db_path = data_dir.join(DB_FILENAME);

    // 경로가 UTF-8이 아니면 CWD 상대 "data.db"로 폴백하지 않고 즉시 중단 —
    // 조용히 다른 위치에 새 DB가 생기면 데이터가 두 파일로 갈라진다.
    let db_path_str = db_path.to_str().ok_or_else(|| {
        anyhow::anyhow!("데이터 디렉토리 경로가 UTF-8이 아닙니다: {}", db_path.display())
    })?;
    let db = db::init_pool(db_path_str).await?;
    tracing::info!("database ready");

    let mut secret_bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut secret_bytes);
    let jwt_secret: String = secret_bytes.iter().map(|b| format!("{:02x}", b)).collect();

    let server_addr = format!("{}:{}", detect_lan_ip(), config.port);
    let state = AppState { db, jwt_secret, db_path: db_path.clone(), server_addr };

    let app = build_router(state);

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("listening on http://{}", addr);
    // ConnectInfo<SocketAddr>를 통해 핸들러가 클라이언트 IP를 추출할 수 있게 한다.
    // 백업 다운로드·비밀번호 변경 audit log(2차 감사 소유자 라운드 #5·#6)에 사용.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    ).await?;

    Ok(())
}

// ──────────────────────────────────────────────────────────────────────────────
// Windows 릴리스 빌드: 트레이 아이콘 + 브라우저 자동 열기
// ──────────────────────────────────────────────────────────────────────────────

#[cfg(all(target_os = "windows", not(feature = "dev")))]
fn main() {
    let data_dir = match data_dir() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("데이터 디렉토리 준비 실패: {}", e);
            show_error_dialog(
                "학교장추천 관리 시스템 — 시작 실패",
                &format!("데이터 디렉토리를 준비할 수 없습니다:\n{}", e),
            );
            std::process::exit(1);
        }
    };
    // 트레이 아이콘과 같은 수명으로 유지 — drop되면 이후 파일 로그가 flush되지 않는다.
    let _log_guard = init_logging(&data_dir);

    let config = load_config(&data_dir);
    let port = config.port;
    let db_path = data_dir.join(DB_FILENAME);

    // tokio 런타임을 수동 생성 (메인 스레드를 tokio에 넘기지 않기 위해)
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio 런타임 생성 실패");

    // DB 초기화 성공 여부에 따라 정상/Degraded 라우터를 분기한다.
    // Degraded 모드에서도 서버는 기동하여 브라우저에서 에러 확인 가능.
    enum DbOutcome {
        Normal(sqlx::SqlitePool),
        Degraded(String), // 브라우저로 전달할 에러 JSON
    }

    // 경로가 UTF-8이 아니면 CWD 상대 "data.db"로 폴백하지 않고 Degraded 모드로 —
    // 자동시작 시 CWD는 System32라서 조용히 엉뚱한 위치에 새 DB가 생긴다.
    let outcome = match db_path.to_str() {
        None => {
            tracing::error!("데이터 디렉토리 경로가 UTF-8이 아닙니다: {}", db_path.display());
            DbOutcome::Degraded(
                serde_json::json!({
                    "code": "SERVER_ERROR",
                    "message": format!(
                        "데이터 디렉토리 경로를 처리할 수 없습니다 (UTF-8 아님): {}",
                        db_path.display()
                    ),
                })
                .to_string(),
            )
        }
        Some(db_path_str) => match rt.block_on(db::init_pool(db_path_str)) {
        Ok(pool) => {
            tracing::info!("database ready");
            DbOutcome::Normal(pool)
        }
        Err(e) => {
            tracing::error!("데이터베이스 초기화 오류: {}", e);
            let error_json = if let Some(schema_err) = e.downcast_ref::<db::SchemaTooNewError>() {
                serde_json::json!({
                    "code": "SCHEMA_TOO_NEW",
                    "message": schema_err.to_string(),
                    "db_ver": schema_err.db_ver,
                    "app_ver": schema_err.app_ver,
                })
                .to_string()
            } else {
                serde_json::json!({
                    "code": "SERVER_ERROR",
                    "message": format!("서버 초기화 중 오류가 발생했습니다: {}", e),
                })
                .to_string()
            };
            DbOutcome::Degraded(error_json)
        }
        },
    };

    let rt_handle = rt.handle().clone();

    let (app, opt_db) = match outcome {
        DbOutcome::Normal(pool) => {
            let mut secret_bytes = [0u8; 32];
            rand::rngs::OsRng.fill_bytes(&mut secret_bytes);
            let jwt_secret: String =
                secret_bytes.iter().map(|b| format!("{:02x}", b)).collect();
            let server_addr = format!("{}:{}", detect_lan_ip(), port);
            let state = AppState {
                db: pool.clone(),
                jwt_secret,
                db_path: db_path.clone(),
                server_addr,
            };
            (build_router(state), Some(pool))
        }
        DbOutcome::Degraded(error_json) => (build_degraded_router(error_json), None),
    };

    let addr = format!("0.0.0.0:{}", port);

    // 서버가 바인딩되면 Ok(()), 실패하면 Err(메시지) 전송
    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<(), String>>();

    std::thread::spawn(move || {
        rt.block_on(async move {
            match tokio::net::TcpListener::bind(&addr).await {
                Ok(listener) => {
                    tracing::info!("listening on http://{}", addr);
                    let _ = ready_tx.send(Ok(()));
                    // ConnectInfo<SocketAddr>를 통해 핸들러가 클라이언트 IP를 추출할 수 있게 한다.
                    // 백업 다운로드·비밀번호 변경 audit log(2차 감사 소유자 라운드 #5·#6)에 사용.
                    let make_service =
                        app.into_make_service_with_connect_info::<std::net::SocketAddr>();
                    if let Err(e) = axum::serve(listener, make_service).await {
                        eprintln!("서버 오류: {}", e);
                    }
                }
                Err(e) => {
                    let _ = ready_tx.send(Err(e.to_string()));
                }
            }
        });
    });

    match ready_rx.recv() {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            // 포트 바인딩 실패 — 브라우저 접속 자체가 불가하므로 창으로 알림
            let msg = format!(
                "포트 {}에 서버를 시작할 수 없습니다.\n\n{}\n\n다른 프로그램이 해당 포트를 사용 중이거나, \
                 config.json에서 포트 번호를 변경해 주세요.",
                port, e
            );
            show_error_dialog("학교장추천 관리 시스템 — 시작 실패", &msg);
            // 여기서 shutdown_db를 부르지 않는다: 이 시점의 서버 스레드는 이미
            // 종료 중이라 tokio 런타임(rt)이 곧 drop되고, 죽은 런타임에
            // block_on을 걸면 패닉한다. 기동 실패라 쓰기도 마이그레이션뿐이며
            // WAL은 다음 실행에서 재생된다.
            std::process::exit(1);
        }
        Err(_) => {
            show_error_dialog(
                "학교장추천 관리 시스템 — 시작 실패",
                "서버 스레드가 비정상 종료되었습니다.",
            );
            // 위와 같은 이유로 shutdown_db를 부르지 않는다 (서버 스레드 사망 =
            // 런타임 drop).
            std::process::exit(1);
        }
    }

    let url = format!("http://localhost:{}", port);

    // 자동 실행 설정 — DB가 없는 Degraded 모드에서는 건너뜀
    let exe_path = std::env::current_exe()
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    // 트레이 아이콘 설정
    use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, TrayIconBuilder};

    let icon = {
        const ICON_BYTES: &[u8] = include_bytes!("../assets/icon.ico");
        let img = image::load_from_memory(ICON_BYTES)
            .expect("assets/icon.ico 로드 실패")
            .into_rgba8();
        let (w, h) = img.dimensions();
        Icon::from_rgba(img.into_raw(), w, h).expect("트레이 아이콘 생성 실패")
    };

    // 트레이에 표시할 프로그램 정보. 인원제한 O/X 두 개를 함께 돌리면 트레이에 같은 아이콘이
    // 둘 뜨는데, 어느 쪽이 어느 프로그램인지 알 방법이 있어야 한다 (이슈 #30).
    // 제목·설명은 DB(app_configs), 포트는 config.json 이라 출처가 둘이다.
    //
    // 여기서 한 번 읽고 끝이다 — 설정 탭에서 제목을 바꾸면 다음 실행부터 반영된다.
    // 트레이 핸들을 붙들고 갱신하려면 스레드 경계를 넘어야 해서, 설정 화면에 재시작 안내를 뒀다.
    let (app_title, app_desc) = match opt_db {
        Some(ref pool) => match rt_handle.block_on(async {
            let mut conn = pool.acquire().await?;
            handlers::app_info::read_app_info(&mut conn).await
        }) {
            Ok(info) => (info.title, info.desc),
            // 표시용 문구라 기동을 막지 않는다. 대신 원인을 남긴다 —
            // 버리면 "왜 기본 문구가 떴나"를 로그로 되짚을 수 없다.
            Err(e) => {
                tracing::warn!("트레이용 제목 조회 실패, 기본 문구 사용: {}", e);
                (
                    handlers::app_info::DEFAULT_TITLE.to_string(),
                    handlers::app_info::DEFAULT_DESC.to_string(),
                )
            }
        },
        None => (
            handlers::app_info::DEFAULT_TITLE.to_string(),
            "서버 오류".to_string(),
        ),
    };

    let menu = Menu::new();

    // 메뉴 맨 위에 제목·설명·포트를 둔다. 툴팁은 마우스를 올려야 뜨고 Windows 에서
    // 잘 나타나지 않는 경우가 있어서, 아이콘을 눌렀을 때 항상 보이는 자리에도 적는다.
    // 누를 수 없는 항목(enabled=false)이라 동작과 섞이지 않는다.
    let title_item = MenuItem::new(&app_title, false, None);
    menu.append(&title_item).expect("메뉴 항목 추가 실패");
    let desc_item = if app_desc.is_empty() {
        None
    } else {
        let item = MenuItem::new(&app_desc, false, None);
        menu.append(&item).expect("메뉴 항목 추가 실패");
        Some(item)
    };
    let port_item = MenuItem::new(format!("포트 {}", port), false, None);
    menu.append(&port_item).expect("메뉴 항목 추가 실패");
    menu.append(&PredefinedMenuItem::separator()).expect("메뉴 항목 추가 실패");
    let _ = &desc_item;

    let open_item = MenuItem::new("열기", true, None);
    let quit_item = MenuItem::new("종료", true, None);

    // 자동 실행 토글은 DB가 있는 정상 모드에서만 표시
    let autostart_state: Option<(CheckMenuItem, sqlx::SqlitePool)> =
        if let Some(ref pool) = opt_db {
            let autostart_on = match rt_handle.block_on(get_autostart(pool)) {
                Ok(on) => {
                    if on {
                        autostart_registry_set(&exe_path);
                    } else {
                        autostart_registry_remove(&exe_path);
                    }
                    on
                }
                Err(e) => {
                    // 설정을 모르는 상태에서 레지스트리를 건드리지 않는다
                    tracing::warn!("자동 실행 설정 조회 실패 — 레지스트리 미변경: {}", e);
                    true
                }
            };
            let item = CheckMenuItem::new("시작 시 자동 실행", true, autostart_on, None);
            menu.append(&item).expect("메뉴 항목 추가 실패");
            menu.append(&PredefinedMenuItem::separator()).expect("메뉴 항목 추가 실패");
            Some((item, pool.clone()))
        } else {
            None
        };

    menu.append(&open_item).expect("메뉴 항목 추가 실패");
    menu.append(&quit_item).expect("메뉴 항목 추가 실패");

    // 툴팁에도 같은 정보를 담는다 — 마우스를 올렸을 때 굳이 메뉴를 열지 않아도 되게.
    let tooltip = if app_desc.is_empty() {
        format!("{} (포트 {})", app_title, port)
    } else {
        format!("{} — {} (포트 {})", app_title, app_desc, port)
    };

    let _tray = TrayIconBuilder::new()
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_tooltip(&tooltip)
        .build()
        .expect("트레이 생성 실패");

    let menu_channel = MenuEvent::receiver();

    // Win32 메시지 루프 (메인 스레드에서 실행 필수)
    unsafe {
        let mut msg: win32::MSG = std::mem::zeroed();
        loop {
            let ret = win32::GetMessageW(&mut msg, 0, 0, 0);
            if ret == 0 || ret == -1 {
                break;
            }
            win32::TranslateMessage(&msg);
            win32::DispatchMessageW(&msg);

            while let Ok(event) = menu_channel.try_recv() {
                if let Some((ref autostart_item, ref db_for_tray)) = autostart_state {
                    if event.id == *autostart_item.id() {
                        let new_state = autostart_item.is_checked();
                        if new_state {
                            autostart_registry_set(&exe_path);
                        } else {
                            autostart_registry_remove(&exe_path);
                        }
                        rt_handle.block_on(save_autostart(db_for_tray, new_state));
                        continue;
                    }
                }
                if event.id == *open_item.id() {
                    let _ = webbrowser::open(&url);
                } else if event.id == *quit_item.id() {
                    if let Some(ref pool) = opt_db {
                        shutdown_db(&rt_handle, pool);
                    }
                    std::process::exit(0);
                }
            }
        }
    }
}

/// DB 초기화 실패 시 정적 에셋은 제공하면서 모든 /api/* 요청에 503을 반환하는 라우터.
/// 브라우저에서 접속한 모든 클라이언트가 에러 화면을 볼 수 있다.
#[cfg(all(target_os = "windows", not(feature = "dev")))]
fn build_degraded_router(error_json: String) -> Router {
    use axum::{
        body::Body,
        http::{header, StatusCode},
        response::Response,
    };
    use std::sync::Arc;

    let body = Arc::new(error_json);

    Router::new()
        .nest(
            "/api",
            Router::new().fallback(move || {
                let b = body.clone();
                async move {
                    Response::builder()
                        .status(StatusCode::SERVICE_UNAVAILABLE)
                        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
                        .body(Body::from((*b).clone()))
                        .unwrap()
                }
            }),
        )
        .fallback(static_handler)
}

fn build_router(state: AppState) -> Router {
    let protected_auth = Router::new()
        .route("/admin/password", put(handlers::auth::change_admin_password))
        .route("/db-backup", get(handlers::system::download_db_backup))
        .route_layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::require_admin,
        ));

    let auth_routes = Router::new()
        .route("/admin/status", get(handlers::auth::admin_status))
        .route("/admin", post(handlers::auth::admin_login))
        .route("/teacher", post(handlers::auth::teacher_login))
        .merge(protected_auth);

    let admin_routes = Router::new()
        .route("/overview", get(handlers::overview::get_overview))
        // 제목·부제 저장은 관리자만. 읽기(GET)는 로그인 화면도 필요해서 공개 라우트에 있다
        .route("/app-info", put(handlers::app_info::update_app_info))
        // classes GET은 로그인 폼(반 목록 조회)에서도 필요하므로 공개 라우트에 별도 등록
        .route("/students", get(handlers::students::list_students))
        .route("/students/grade-options", get(handlers::students::grade_options))
        .route("/students/template", get(handlers::students::download_template))
        .route("/students/export", get(handlers::students::export_students))
        .route("/students/import", post(handlers::students::import_students))
        .route("/students/enrolled/template", get(handlers::students::enrolled_template))
        .route("/students/enrolled/export", get(handlers::students::export_enrolled))
        .route("/students/enrolled/import", post(handlers::students::import_enrolled))
        .route("/students/enrolled/add", post(handlers::students::add_enrolled))
        .route("/students/graduated/template", get(handlers::students::graduated_template))
        .route("/students/graduated/export", get(handlers::students::export_graduated))
        .route("/students/graduated/import", post(handlers::students::import_graduated))
        .route("/students/graduated/add", post(handlers::students::add_graduated))
        .route("/students/:id", delete(handlers::students::delete_student))
        .route("/classes/template", get(handlers::classes::classes_template))
        .route("/classes/export", get(handlers::classes::export_classes))
        .route("/classes/import", post(handlers::classes::import_classes))
        .route(
            "/classes/:grade/:class_no",
            put(handlers::classes::upsert_class)
                .delete(handlers::classes::delete_class),
        )
        .route("/areas", get(handlers::areas::list_areas))
        .route("/areas", post(handlers::areas::create_area))
        .route("/areas/score-template/:name", get(handlers::areas::score_template))
        .route("/areas/:id", put(handlers::areas::update_area))
        .route("/areas/:id", delete(handlers::areas::delete_area))
        .route("/areas/:id/numeric-table/list",     get(handlers::area_data::numeric_table_list))
        .route("/areas/:id/numeric-table/template", get(handlers::area_data::numeric_table_template))
        .route("/areas/:id/numeric-table/export",   get(handlers::area_data::numeric_table_export))
        .route("/areas/:id/numeric-table/import",  post(handlers::area_data::numeric_table_import))
        .route("/areas/:id/category-map/list",     get(handlers::area_data::category_map_list))
        .route("/areas/:id/category-map/template", get(handlers::area_data::category_map_template))
        .route("/areas/:id/category-map/export",   get(handlers::area_data::category_map_export))
        .route("/areas/:id/category-map/import",  post(handlers::area_data::category_map_import))
        .route("/areas/:id/base-data/list",     get(handlers::area_data::base_data_list))
        .route("/areas/:id/base-data/template", get(handlers::area_data::base_data_template))
        .route("/areas/:id/base-data/export",   get(handlers::area_data::base_data_export))
        .route("/areas/:id/base-data/import",  post(handlers::area_data::base_data_import))
        .route("/areas/:id/base-data/external/daegyo/preview", post(handlers::external_import::daegyo_preview))
        .route("/areas/:id/base-data/external/daegyo/import",  post(handlers::external_import::daegyo_import))
        .route("/areas/:id/base-data/external/univ/preview",   post(handlers::external_import::univ_preview))
        .route("/areas/:id/base-data/external/univ/import",    post(handlers::external_import::univ_import))
        .route("/area-score-preview", post(handlers::teacher_areas::teacher_area_score_preview))
        .route("/universities", get(handlers::universities::list_universities))
        .route("/universities", post(handlers::universities::create_university))
        .route("/universities/quota-stats", get(handlers::universities::get_quota_stats))
        .route("/universities/quota-stats/export", get(handlers::universities::export_quota_stats))
        .route("/universities/settings/template", get(handlers::universities::settings_template))
        .route("/universities/settings/export", get(handlers::universities::settings_export))
        .route("/universities/settings/preview", post(handlers::universities::settings_preview))
        .route("/universities/settings/import", post(handlers::universities::settings_import))
        .route("/universities/:id", put(handlers::universities::update_university))
        .route("/universities/:id", delete(handlers::universities::delete_university))
        .route("/universities/:id/tracks", get(handlers::universities::list_tracks))
        .route("/universities/:id/tracks", post(handlers::universities::create_track))
        .route("/univ-tracks", get(handlers::universities::list_all_tracks))
        .route("/univ-tracks/:id", put(handlers::universities::update_track))
        .route("/univ-tracks/:id", delete(handlers::universities::delete_track))
        .route("/univ-tracks/:id/recommended-list", get(handlers::universities::get_track_recommended_list))
        .route("/rounds", get(handlers::rounds::list_rounds))
        .route("/rounds/open", post(handlers::rounds::open_round))
        .route("/rounds/:id/close", put(handlers::rounds::close_round))
        .route("/rounds/:id/reopen", put(handlers::rounds::reopen_round))
        .route("/rounds/:id/finalize", put(handlers::rounds::finalize_round))
        .route("/rounds/:id/calculate", post(handlers::scoring::calculate_scores))
        .route("/rounds/:id/auto-recommend", post(handlers::scoring::auto_recommend_results))
        .route("/rounds/:id/auto-recommend/univ/:univ_id", post(handlers::scoring::auto_recommend_results_univ))
        .route("/rounds/:id/results", get(handlers::scoring::get_results))
        .route("/rounds/:id/results/export", get(handlers::scoring::export_results))
        .route("/rounds/:id/summary/export", get(handlers::scoring::export_round_summary))
        .route("/rounds/:id/confirmation-status", get(handlers::round_confirmations::admin_get_confirmation_status))
        .route("/score-preview", get(handlers::scoring::score_preview))
        .route("/audit-logs", get(handlers::audit::list_audit_logs))
        .route("/audit-logs/export", get(handlers::audit::export_audit_logs))
        .route("/applications", get(handlers::applications::admin_list_applications))
        .route(
            "/applications/:sid/:tid/:rid/abandon",
            put(handlers::applications::abandon_application),
        )
        .route(
            "/applications/:sid/:tid/:rid/exclude",
            put(handlers::applications::exclude_application),
        )
        .route(
            "/applications/:sid/:tid/:rid/exclude",
            delete(handlers::applications::clear_application_exclusion),
        )
        .route(
            "/applications/:sid/:tid/:rid/department",
            put(handlers::applications::update_application_department),
        )
        .route(
            "/results/:sid/:tid/:rid/recommend",
            put(handlers::scoring::recommend_result),
        )
        .route(
            "/results/:sid/:tid/:rid/unrecommend",
            put(handlers::scoring::unrecommend_result),
        )
        .route_layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::require_admin,
        ));

    let teacher_routes = Router::new()
        .route("/students", get(handlers::applications::teacher_list_students))
        .route("/universities", get(handlers::universities::list_universities))
        .route("/universities/:id/tracks", get(handlers::universities::list_tracks))
        .route("/univ-tracks", get(handlers::universities::list_all_tracks))
        .route("/applications", get(handlers::applications::teacher_list_applications))
        .route("/applications", post(handlers::applications::teacher_create_application))
        .route(
            "/applications/:sid/:tid/:rid",
            delete(handlers::applications::teacher_delete_application),
        )
        .route(
            "/applications/:sid/:tid/:rid/abandon",
            put(handlers::applications::teacher_abandon_application),
        )
        .route(
            "/applications/:sid/:tid/:rid/department",
            put(handlers::applications::teacher_update_application_department),
        )
        .route("/password", put(handlers::applications::teacher_change_password))
        .route("/area-context", get(handlers::teacher_areas::teacher_area_context))
        .route("/area-score-preview", post(handlers::teacher_areas::teacher_area_score_preview))
        .route("/results", get(handlers::scoring::teacher_get_results))
        // 문자 일괄발송용 CSV (이슈 #24) — 라운드별 / 마감된 전 라운드
        .route("/results/csv", get(handlers::teacher_export::teacher_all_results_csv))
        .route("/rounds/:id/results/csv", get(handlers::teacher_export::teacher_round_results_csv))
        .route("/rounds/:id/confirm", get(handlers::round_confirmations::teacher_get_confirmation))
        .route("/rounds/:id/confirm", post(handlers::round_confirmations::teacher_confirm_round))
        .route("/rounds/:id/confirm", delete(handlers::round_confirmations::teacher_revoke_confirmation))
        .route_layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::require_teacher,
        ));

    let api = Router::new()
        .route("/health", get(health))
        .route("/version", get(handlers::system::get_version))
        // 로그인·시작·서버오류 화면이 인증 전에 제목을 그려야 하므로 공개
        .route("/app-info", get(handlers::app_info::get_app_info))
        .route("/rounds/current", get(handlers::rounds::get_current_round))
        .route("/classes", get(handlers::classes::list_classes))
        .nest("/auth", auth_routes)
        .merge(admin_routes)
        .nest("/teacher", teacher_routes);

    let app = middleware::with_upload_guards(Router::new().nest("/api", api))
        .layer(CorsLayer::permissive())
        .with_state(state);

    #[cfg(not(feature = "dev"))]
    let app = app.fallback(static_handler);

    app
}

async fn health() -> &'static str {
    "ok"
}

#[cfg(not(feature = "dev"))]
async fn static_handler(uri: axum::http::Uri) -> axum::response::Response {
    use axum::{
        body::Body,
        http::{header, StatusCode},
        response::Response,
    };

    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };

    match frontend::Assets::get(path) {
        Some(file) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            Response::builder()
                .header(header::CONTENT_TYPE, mime.as_ref())
                .body(Body::from(file.data.into_owned()))
                .unwrap()
        }
        None => match frontend::Assets::get("index.html") {
            Some(file) => Response::builder()
                .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                .body(Body::from(file.data.into_owned()))
                .unwrap(),
            None => Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Body::empty())
                .unwrap(),
        },
    }
}
