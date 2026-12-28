use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};
use tokio::sync::broadcast;
use uuid::Uuid;

#[derive(Clone, Default)]
pub struct WSHub {
    // Menggunakan Arc<str> agar broadcast ke ratusan client tidak menyalin String berulang kali
    rooms: Arc<RwLock<HashMap<Uuid, broadcast::Sender<Arc<str>>>>>,
}

impl WSHub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(&self, room_id: Uuid) -> broadcast::Receiver<Arc<str>> {
        // Cek dengan read lock agar tidak memblokir pembaca lain
        if let Some(tx) = self.rooms.read().unwrap().get(&room_id) {
            return tx.subscribe();
        }

        // Jika room belum ada, buat baru dan ambil write lock
        let mut rooms = self.rooms.write().unwrap();
        let tx = rooms
            .entry(room_id)
            .or_insert_with(|| broadcast::channel(256).0);
        tx.subscribe()
    }

    pub fn broadcast(&self, room_id: Uuid, message: String) {
        if let Some(tx) = self.rooms.read().unwrap().get(&room_id) {
            let shared: Arc<str> = Arc::from(message);
            let _ = tx.send(shared);
        }
    }

    pub fn cleanup_if_empty(&self, room_id: Uuid) {
        let mut rooms = self.rooms.write().unwrap();
        if let Some(tx) = rooms.get(&room_id) {
            if tx.receiver_count() == 0 {
                rooms.remove(&room_id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_room_broadcast_isolation_and_cleanup() {
        let hub = WSHub::new();
        let room_a = Uuid::new_v4();
        let room_b = Uuid::new_v4();

        let mut rx_a = hub.subscribe(room_a);
        let mut rx_b = hub.subscribe(room_b);

        hub.broadcast(room_a, "message A".to_string());

        // Assert bahwa room A mendapatkan pesan
        let message = rx_a.recv().await.unwrap();
        assert_eq!(&*message, "message A");

        // Assert bahwa room B tidak menerima pesan A
        assert!(rx_b.try_recv().is_err());

        // rx_a di-drop, cleanup harus menghapus room_a dari HashMap
        drop(rx_a);
        hub.cleanup_if_empty(room_a);
        assert!(!hub.rooms.read().unwrap().contains_key(&room_a));
    }
}