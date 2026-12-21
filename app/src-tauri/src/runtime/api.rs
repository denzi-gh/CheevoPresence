use cheevo_core::achievements::Progress;
use cheevo_core::ra::{
    Credentials, GameInfo, GameMetadata, PlayerGame, RaClient, RaError, UserActivity,
};

type Answer<T> = Result<T, RaError>;

pub trait RaApi: Clone + Send + Sync + 'static {
    fn user_activity(
        &self,
        user: &Credentials,
    ) -> impl Future<Output = Answer<UserActivity>> + Send;

    fn permissions(&self, user: &Credentials) -> impl Future<Output = Answer<Option<i64>>> + Send;

    fn game_info(
        &self,
        user: &Credentials,
        game_id: u32,
    ) -> impl Future<Output = Answer<GameInfo>> + Send;

    fn game(
        &self,
        user: &Credentials,
        game_id: u32,
    ) -> impl Future<Output = Answer<GameMetadata>> + Send;

    fn user_progress(
        &self,
        user: &Credentials,
        game_id: u32,
    ) -> impl Future<Output = Answer<Progress>> + Send;

    fn recent_games(
        &self,
        user: &Credentials,
        limit: u32,
    ) -> impl Future<Output = Answer<Vec<PlayerGame>>> + Send;

    fn player_game(
        &self,
        user: &Credentials,
        game_id: u32,
    ) -> impl Future<Output = Answer<Vec<PlayerGame>>> + Send;
}

impl RaApi for RaClient {
    async fn user_activity(&self, user: &Credentials) -> Answer<UserActivity> {
        self.user_activity(user).await
    }

    async fn permissions(&self, user: &Credentials) -> Answer<Option<i64>> {
        self.permissions(user).await
    }

    async fn game_info(&self, user: &Credentials, game_id: u32) -> Answer<GameInfo> {
        self.game_info(user, game_id).await
    }

    async fn game(&self, user: &Credentials, game_id: u32) -> Answer<GameMetadata> {
        self.game(user, game_id).await
    }

    async fn user_progress(&self, user: &Credentials, game_id: u32) -> Answer<Progress> {
        self.user_progress(user, game_id).await
    }

    async fn recent_games(&self, user: &Credentials, limit: u32) -> Answer<Vec<PlayerGame>> {
        self.recent_games(user, limit).await
    }

    async fn player_game(&self, user: &Credentials, game_id: u32) -> Answer<Vec<PlayerGame>> {
        self.player_game(user, game_id).await
    }
}
