# Time Tracker - macOS Desktop App

A macOS-first, local-only time tracking desktop application built with Tauri v2, React, and Tailwind CSS v4. Automatically tracks your active applications and window titles to help you understand how you spend your time.

## Features

- **Automatic Tracking**: Polls every 2 seconds to detect the frontmost macOS application and active window title
- **Local Storage**: All data stored locally in SQLite (no cloud, no tracking)
- **Session Management**: View today's sessions with app name, window title, start/end times, and duration
- **Daily Summary**: See aggregated time spent per application
- **Project & Customer Management**: Create projects and customers, then assign sessions to them
- **App Exclusion**: Exclude specific apps from being tracked
- **Real-time Status**: Visual indicator showing tracking status

## Tech Stack

- **Frontend**: React 19 + TypeScript + Vite + Tailwind CSS v4
- **Backend**: Tauri v2 + Rust
- **Database**: SQLite with sqlx
- **macOS Integration**: osascript for System Events access

## Prerequisites

- **macOS** (this app is macOS-specific due to osascript usage)
- **Node.js** 18+ and npm
- **Rust** 1.70+
- **Xcode Command Line Tools**

## macOS Permissions

This app requires **Accessibility** and **Screen Recording** permissions to detect the frontmost application and window titles.

### Granting Permissions

1. Open **System Settings** > **Privacy & Security**
2. Go to **Accessibility** and add the Time Tracker app
3. Go to **Screen Recording** (if needed) and add the Time Tracker app
4. You may need to restart the app after granting permissions

When you first run the app, macOS will prompt you to grant these permissions.

## Development Setup

1. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd tauri-time-tracker
   ```

2. **Install frontend dependencies**:
   ```bash
   npm install
   ```

3. **Run in development mode**:
   ```bash
   npm run tauri dev
   ```

   This will:
   - Start the Vite dev server
   - Compile the Rust backend
   - Launch the Tauri app in development mode with hot-reload

## Building for Production

```bash
npm run tauri build
```

The built app will be in `src-tauri/target/release/bundle/macos/`.

## Usage

1. **Start Tracking**: Click the "Start Tracking" button in the header
2. **View Sessions**: Sessions appear automatically as you switch between apps
3. **Create Projects/Customers**: Use the bottom section to create projects and customers
4. **Assign Sessions**: Use the dropdowns in each session to assign a project/customer
5. **Exclude Apps**: Click "Exclude App" on any session to prevent that app from being tracked
6. **Stop Tracking**: Click "Stop Tracking" when you want to pause tracking

## Database

The SQLite database is stored in the app's data directory:
- macOS: `~/Library/Application Support/com.tauri.dev/timetracker.db`

### Schema

- **app_sessions**: Tracks each app/window session with timestamps
- **projects**: User-created projects
- **customers**: User-created customers  
- **excluded_apps**: Apps that should not be tracked

## Architecture

### Backend (Rust)

- **tracker.rs**: Implements the polling loop and macOS app detection via osascript
- **db.rs**: Database initialization and helper functions
- **commands.rs**: Tauri commands exposed to the frontend
- **lib.rs**: App entry point and setup

### Frontend (React)

- **Header**: Control panel with start/stop/refresh
- **SessionsList**: Displays today's sessions with assignment controls
- **DailySummary**: Aggregated view of time per app
- **ProjectsCustomers**: Management interface for projects and customers

## Limitations

- **macOS Only**: Uses AppleScript/System Events for app detection
- **No Idle Detection**: Currently does not detect user idle time (future enhancement)
- **Polling-based**: Checks active app every 2 seconds (configurable)

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
