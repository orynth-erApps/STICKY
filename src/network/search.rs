use crate::*;

pub(crate) async fn find_peers() -> Result<Vec<Peer>, String> {
    tokio::task::spawn_blocking(|| {
        let daemon = ServiceDaemon::new().map_err(|e| e.to_string())?;
        let receiver = daemon
            .browse("_sticky._tcp.local.")
            .map_err(|e| e.to_string())?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let mut peers = Vec::new();
        while let Some(remaining) = deadline.checked_duration_since(std::time::Instant::now()) {
            match receiver.recv_timeout(remaining) {
                Ok(ServiceEvent::ServiceResolved(info)) => {
                    if let Some(address) = info.get_addresses().iter().next() {
                        let peer = Peer {
                            name: info.get_fullname().to_owned(),
                            address: address.to_string(),
                            port: info.get_port(),
                        };
                        if !peers.iter().any(|existing: &Peer| {
                            existing.name == peer.name && existing.address == peer.address
                        }) {
                            peers.push(peer);
                        }
                    }
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        let _ = daemon.shutdown();
        Ok::<Vec<Peer>, String>(peers)
    })
    .await
    .map_err(|e| e.to_string())?
}

pub(super) async fn discover_peers(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    match find_peers().await {
        Ok(peers) => Json(peers).into_response(),
        Err(e) => error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Поиск Sticky завершился с ошибкой: {e}"),
        ),
    }
}
