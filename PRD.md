# PRODUCT REQUIREMENTS DOCUMENT (PRD)
# Local Music Player for Linux

**Project Name:** Muse  
**Platform:** Linux Desktop  
**Application Type:** Native Desktop Application  
**Primary Language:** Rust  
**UI Framework:** GTK4 + Libadwaita  
**Audio Engine:** GStreamer  
**Database:** SQLite  
**Version:** 1.0

---

# 1. Project Overview

Muse is a desktop music player application exclusively for Linux, designed to play the user's local music collection.

The application focuses on an offline music listening experience, a minimalist interface with a Neobrutalist design language, lightweight performance, and convenient music collection management.

Muse is not a music streaming service. All music comes from the user's local files.

The application must be able to read music metadata, display album artwork, manage playlists, read .lrc lyric files, and provide a responsive music playback experience.

# 2. Project Goals

Main goals of developing Muse:

1. Provide a local music player exclusively for Linux.
2. Support various popular audio formats.
3. Provide automatic music collection management.
4. Support synchronized lyrics using .lrc files.
5. Have a modern, minimalist, intuitive interface with a Neobrutalist aesthetic.
6. Run fully offline after installation.
7. Prioritize CPU and RAM efficiency.

# 3. Target Users

Linux users who:

- Have a local music collection.
- Store music in MP3, FLAC, WAV, and other formats.
- Want a music player without streaming services.
- Appreciate a minimalist interface with bold, distinctive visual character.
- Want simple but complete music management.

# 4. Technology Stack

## Core
- Rust as the primary programming language.
- GTK4 for the desktop interface.
- Libadwaita for UI components.
- GStreamer as the audio playback engine.
- SQLite for local data storage.

## Supporting Libraries
- Lofty for reading audio metadata.
- Serde for data serialization and deserialization.
- Rusqlite for SQLite communication.
- Anyhow for error handling.

## Architecture
The application uses module separation based on responsibility:

- UI Layer
- Audio Engine Layer
- Music Library Layer
- Metadata Layer
- Lyrics Layer
- Database Layer

# 5. Core Features

## 5.1 Music Library

The application provides local music collection management features.

Requirements:

- Users can add one or multiple music folders.
- The application can scan folders recursively.
- Music files found are automatically added to the library.
- Users can rescan.
- The application must not move, rename, or delete original music files.
- File information is stored using absolute paths.
- Already registered files must not be duplicated.
- Files that are no longer found must be marked as unavailable.

Music information displayed:

- Title
- Artist
- Album
- Album Artist
- Genre
- Duration
- Track Number
- Release Year
- File Format
- Bitrate
- Sample Rate
- Album Artwork

## 5.2 Audio Playback

The application uses GStreamer for audio playback.

Features:

- Play
- Pause
- Resume
- Stop
- Next Track
- Previous Track
- Seek
- Volume Control
- Shuffle
- Repeat One
- Repeat All
- Playback Queue
- Playback Position Tracking

Requirements:

- Playback must continue when the user navigates between pages.
- The UI must remain responsive while music is playing.
- Errors reading files must not cause the application to crash.
- If a file cannot be played, display a clear error message.
- Support playback of long-duration music.
- Support gapless playback between tracks if possible through audio engine configuration.

## 5.3 Audio Format Support

Target formats:

- MP3
- FLAC
- WAV
- OGG Vorbis
- OPUS
- AAC
- M4A
- AIFF
- ALAC
- WMA
- APE

Format support must follow the available GStreamer decoders.

The application must provide information if a certain format or codec is not supported.

Do not claim all formats are supported before testing is performed.

## 5.4 Lyrics System

The lyrics feature is one of Muse's main features.

The application must support external .lrc files.

Lyrics search rules:

1. Search for an .lrc file with the same name as the audio file.
2. Prioritize lyric files in the same directory.
3. If not found, display "lyrics unavailable" status.

Example:

music/
├── song.mp3
└── song.lrc

LRC format that must be supported:

- Timestamp [mm:ss.xx]
- Multiple timestamps on a single line.
- LRC metadata such as [ar:], [ti:], [al:], [by:].
- Offset [offset:].

Lyrics synchronization:

- The active lyric line must follow the playback position.
- The active line is highlighted.
- Lyrics automatically scroll to follow the active line.
- Users can adjust lyrics offset.
- Users can select a lyric line to jump to the related timestamp.

If lyrics are unavailable, the application must still be able to play music normally.

Additional lyric requirements:

- Support both .lrc and enhanced LRC (word-level timestamps [mm:ss.xx]word<mm:ss.xx>) where available.
- Support embedded lyrics in audio metadata (e.g., ID3 USLT/SYLT, Vorbis LYRICS) as a fallback when no external .lrc file exists.
- Support .lrc files with UTF-8 and UTF-16 encodings, with automatic encoding detection.
- Handle malformed .lrc files gracefully without crashing (skip invalid lines, log warnings).
- Support plain-text lyrics (.txt with the same base name) as a non-synchronized fallback display.
- Provide a lyrics search order: same-directory .lrc → embedded metadata lyrics → .txt fallback → unavailable.
- Allow users to manually load a custom .lrc file for a track.
- Cache parsed lyrics in memory to avoid re-parsing on every playback seek.
- Support large .lrc files (thousands of lines) without UI lag.
- Display LRC metadata (title, artist, album, by) when available, if the user enables it in settings.

## 5.5 Playlist Management

Features:

- Create playlist.
- Rename playlist.
- Delete playlist.
- Add songs to playlist.
- Remove songs from playlist.
- Reorder songs.
- Play entire playlist.
- Persist playlists after the application closes.

Playlists must be stored in the local database.

## 5.6 Search

Search must support:

- Song title.
- Artist name.
- Album name.
- Genre.

Search must be responsive and must not cause the UI to freeze.

## 5.7 Album Artwork

The application must be able to:

- Read embedded album artwork from audio metadata.
- Display album covers in the library.
- Display covers on the Now Playing page.
- Use a placeholder if artwork is unavailable.
- Cache artwork to reduce repeated file reads.

# 6. User Interface Requirements

## Design Direction

Muse uses a Neobrutalist design approach adapted for the GNOME desktop.

Characteristics of the Neobrutalist design:

- Bold, high-contrast color palette with strong accent colors.
- Thick black borders (2–4px) on cards, buttons, and containers.
- Hard, offset drop shadows (no blur) to create a layered, physical feel.
- Flat colors with no gradients or soft shadows.
- Chunky, prominent typography with clear hierarchy.
- Raw, unpolished aesthetic — deliberate visual "weight" and honesty.
- Visible interactive states — buttons visibly "press down" on click (shadow shifts).
- Consistent with Libadwaita where possible, but with custom CSS overrides to achieve the Neobrutalist look.
- Layout responsive to window size.
- Simple, purposeful animations (e.g., hard shadow shifts, no easing-heavy motion).

## Main Layout

The application uses a sidebar and content area.

### Sidebar

Main menu:

- Home
- Library
- Albums
- Artists
- Playlists
- Settings

### Home Page

Displays:

- Recently Played
- Recently Added
- Most Played
- Quick Access to Playlists

### Library Page

Displays the entire music collection with view options:

- List View
- Grid View

Users can sort by:

- Title
- Artist
- Album
- Duration
- Date Added

### Now Playing

Displays:

- Album Artwork
- Song Title
- Artist
- Album
- Playback Progress
- Playback Controls
- Volume Control
- Shuffle
- Repeat
- Lyrics Access

### Lyrics View

Displays lyrics with a comfortable reading text size.

The active line must be clearly visible, while the lines before and after remain visible.

### Settings Page

Settings:

- Music Library Folders
- Rescan Library
- Theme Preference (Light / Dark / System)
- Default Volume
- Lyrics Offset
- Audio Output Device if supported
- Playback Preferences
- Neobrutalist UI intensity (border thickness / shadow offset) — optional customization

# 7. Database Requirements

Use SQLite.

Main tables:

## tracks
- id
- file_path
- title
- artist
- album
- album_artist
- genre
- duration
- track_number
- release_year
- format
- bitrate
- sample_rate
- artwork_path
- date_added
- last_modified

## playlists
- id
- name
- created_at
- updated_at

## playlist_tracks
- id
- playlist_id
- track_id
- position

## playback_history
- id
- track_id
- played_at
- duration_played

## settings
- key
- value

The database must have appropriate foreign keys and indexes.

Music files and lyric files must not be stored directly as BLOBs in the database.

# 8. Non-Functional Requirements

## Performance
- The application must remain responsive while scanning the library.
- The scanning process must not run on the main UI thread.
- Metadata scanning must be done asynchronously or using a background worker.
- Artwork must use caching.
- RAM usage must be kept to a minimum.

## Reliability
- The application must not crash when encountering corrupt files.
- The database must remain consistent.
- Music playback must be recoverable after an error.
- Original user files must not be modified.

## Offline First
- All main features must work without an internet connection.
- No dependency on streaming services.
- No user data is sent to external servers.

# 9. Application Behavior

- On first launch, the application asks the user to select a music folder.
- After the folder is selected, the application performs scanning.
- Scanning results are saved to SQLite.
- When the application is reopened, the library is loaded from the database.
- The application can rescan to detect new files or file changes.
- When a song is played, song information and progress are updated periodically.
- When the application closes, playback state and important settings are saved as needed.

# 10. MVP Scope

The first version must focus on the following features:

1. Native Linux application.
2. Music folder scanning.
3. Audio metadata extraction.
4. MP3, FLAC, WAV, OGG, and OPUS playback.
5. Play, pause, next, previous, seek, and volume.
6. Album artwork.
7. LRC lyrics parsing and synchronization.
8. Playlist management.
9. Search music library.
10. SQLite persistence.

Features such as equalizer, visualizer, advanced audio processing, and audio device management can be developed after the MVP is stable.

# 11. Development Rules

- Use Rust as the main language.
- Use GTK4 and Libadwaita for the UI.
- Use GStreamer as the audio engine.
- Avoid using webviews or Electron.
- Avoid unnecessary dependencies.
- Use a modular architecture.
- Separate UI, business logic, and data access.
- Avoid placing all logic in a single file.
- Handle errors explicitly.
- Do not use mock data as the final implementation.
- Do not claim features are complete before they are actually tested.
- Ensure the application can compile and run on Linux.
- Use official library documentation when implementing features.
- Implement Neobrutalist styling via a dedicated CSS module, not inline scattered styles.
- Ensure accessibility: Neobrutalist contrast must still meet WCAG AA where feasible.

# 12. Definition of Done

Project version 1.0 is declared complete when:

- The application is successfully built and run on Linux.
- Users can add music folders.
- Music can be scanned and displayed.
- Metadata and artwork can be read.
- MVP audio formats play successfully.
- Playback controls function correctly.
- LRC files can be read and synchronized.
- Playlists can be created and saved.
- Music search works.
- The library remains available after the application is closed and reopened.
- The application remains usable without the internet.
- The UI consistently applies the Neobrutalist design language (thick borders, hard shadows, bold colors, visible press states).

---

**Product Vision**

Muse aims to be a lightweight, minimalist, reliable, and comfortable local Linux music player for managing and enjoying personal music collections without dependence on streaming services — with a bold, honest Neobrutalist interface that stands out from generic desktop apps.