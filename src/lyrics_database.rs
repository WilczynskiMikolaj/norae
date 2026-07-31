use rusqlite::{Connection, OptionalExtension, Result, params};

#[derive(Debug, Clone)]
pub struct Lyrics {
    pub plain_lyrics: Option<String>,
    pub synced_lyrics: Option<String>,
}

pub struct LyricsDatabase {
    connection: Connection,
}

impl LyricsDatabase {
    pub fn open(path: &str) -> Result<Self> {
        let connection = Connection::open(path)?;

        connection.execute(
            "
            CREATE TABLE IF NOT EXISTS lyrics (
                id              INTEGER PRIMARY KEY AUTOINCREMENT,
                artist          TEXT NOT NULL,
                title           TEXT NOT NULL,
                album           TEXT NOT NULL,
                duration        INTEGER NOT NULL,
                plain_lyrics    TEXT,
                synced_lyrics   TEXT,
                fetched_at      INTEGER NOT NULL,

                UNIQUE(artist, title, album, duration)
            )
            ",
            [],
        )?;

        Ok(Self { connection })
    }

    pub fn get_song_lyrics(
        &self,
        artist: &str,
        title: &str,
        album: &str,
        duration: i64,
    ) -> Result<Option<Lyrics>> {
        self.connection
            .query_row(
                "
                SELECT synced_lyrics, plain_lyrics
                FROM lyrics
                WHERE artist = ?1
                  AND title = ?2
                  AND album = ?3
                  AND duration BETWEEN ?4 - 2 AND ?4 + 2
                ORDER BY ABS(duration - ?4)
                LIMIT 1
                ",
                params![artist, title, album, duration],
                |row| {
                    Ok(Lyrics {
                        synced_lyrics: row.get(0)?,
                        plain_lyrics: row.get(1)?,
                    })
                },
            )
            .optional()
    }

    pub fn save_lyrics(
        &self,
        artist: &str,
        title: &str,
        album: &str,
        duration: i64,
        plain_lyrics: Option<&str>,
        synced_lyrics: Option<&str>,
    ) -> Result<()> {
        self.connection.execute(
            "
            INSERT INTO lyrics (
                artist,
                title,
                album,
                duration,
                plain_lyrics,
                synced_lyrics,
                fetched_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, unixepoch())
            ON CONFLICT(artist, title, album, duration)
            DO UPDATE SET
                plain_lyrics = excluded.plain_lyrics,
                synced_lyrics = excluded.synced_lyrics,
                fetched_at = excluded.fetched_at
            ",
            params![artist, title, album, duration, plain_lyrics, synced_lyrics],
        )?;

        Ok(())
    }
}
