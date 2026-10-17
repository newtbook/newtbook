use tokio::sync::broadcast;
use newtbook::watcher::VaultChangeEvent;

#[tokio::test]
async fn test_watcher_event_broadcast() {
    let (tx, mut rx1) = broadcast::channel(10);
    let mut rx2 = tx.subscribe();

    let evt = VaultChangeEvent::file_event("vault-1", "modify", "Notes/Daily.md");

    tx.send(evt.clone()).unwrap();

    let r1 = rx1.recv().await.unwrap();
    let r2 = rx2.recv().await.unwrap();

    assert_eq!(r1, evt);
    assert_eq!(r2, evt);

    let setting_evt = VaultChangeEvent::setting_event("vault-1", "core", "editor_font_size", serde_json::json!(16));
    tx.send(setting_evt.clone()).unwrap();

    let s1 = rx1.recv().await.unwrap();
    assert_eq!(s1.kind, "setting_changed");
    assert_eq!(s1.namespace, Some("core".to_string()));
    assert_eq!(s1.key, Some("editor_font_size".to_string()));
    assert_eq!(s1.evaluated_value, Some(serde_json::json!(16)));
}
