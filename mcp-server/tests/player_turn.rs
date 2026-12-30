mod common;

use common::{new_lobby_and_manager, new_session_manager, start_game};
use infrastructure::persistence::SessionPersistenceManager;
use mcp_server::presentation::handlers::{
    KuniIdParams, McpHandlers, SelectDaimyoParams, SessionParams,
};
use rmcp::handler::server::wrapper::Parameters;
use std::sync::Arc;
use tempfile::tempdir;

#[tokio::test]
async fn player_can_match_turn_neighbors_and_scout_report_by_id() {
    let dir = tempdir().unwrap();
    let persistence = Arc::new(SessionPersistenceManager::new(dir.path()));
    let (lobby, manager) = new_lobby_and_manager(persistence.clone());
    let handlers = McpHandlers::new(manager);
    start_game(&lobby, &handlers, "default").await;
    handlers
        .select_daimyo(Parameters(SelectDaimyoParams {
            daimyo_id: 7,
            session_id: None,
        }))
        .await
        .unwrap();

    // 行動順はランダム。尾張が先頭なら進行処理は不要。
    let params = || Parameters(SessionParams::default());
    let status = handlers.get_my_status(params()).await.unwrap();
    if !status.lines().any(|line| line == "手番国ID: 7") {
        assert!(status.contains("自国の手番待ち"));
        assert!(!status.contains("徴兵上限"));
        handlers.progress_turn(params()).await.unwrap();
    }
    let status = handlers.get_my_status(params()).await.unwrap();
    // 再開後も同じ国の手番として読み出せる。
    let handlers = McpHandlers::new(new_session_manager(persistence));
    assert_eq!(status, handlers.get_my_status(params()).await.unwrap());
    assert!(status.lines().any(|line| line == "手番国ID: 7"));
    assert!(status.contains("領国数: 1"));
    assert!(status.contains("隣接敵国数=3 敵ID=[4, 6, 8] 味方ID=[]"));
    assert!(status.contains("今回の操作国ID=7 米=120 忠誠=80 金=200 兵=80 徴兵上限=135"));
    // 未偵察の他国の資源を表示しない。
    assert!(!status.contains("三河"));
    let neighbors = handlers
        .get_neighbor_info(Parameters(KuniIdParams {
            kuni_id: 7,
            session_id: None,
        }))
        .await
        .unwrap();
    assert!(neighbors.contains("三河 (ID: 6) [敵]"));
    let report = handlers.get_other_countries_info(params()).await.unwrap();
    assert!(report.contains("三河 (ID: 6, 領主: "));
    assert!(!report.contains("尾張 (ID: 7,"));
}
