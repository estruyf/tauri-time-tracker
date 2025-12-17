import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface Session {
  id: number;
  app_name: string;
  bundle_id: string | null;
  window_title: string | null;
  start_time: string;
  end_time: string | null;
  duration_seconds: number | null;
  project_id: number | null;
  customer_id: number | null;
}

interface Project {
  id: number;
  name: string;
  created_at: string;
}

interface Customer {
  id: number;
  name: string;
  created_at: string;
}

interface SessionsListProps {
  date: string;
  refreshTrigger: number;
  onExcludeApp: (appName: string) => void;
}

export function SessionsList({ date, refreshTrigger, onExcludeApp }: SessionsListProps) {
  const [sessions, setSessions] = useState<Session[]>([]);
  const [projects, setProjects] = useState<Project[]>([]);
  const [customers, setCustomers] = useState<Customer[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    loadData();
  }, [date, refreshTrigger]);

  const loadData = async () => {
    setLoading(true);
    try {
      const [sessionsData, projectsData, customersData] = await Promise.all([
        invoke<Session[]>('list_sessions_for_date', { date }),
        invoke<Project[]>('list_projects'),
        invoke<Customer[]>('list_customers'),
      ]);
      setSessions(sessionsData);
      setProjects(projectsData);
      setCustomers(customersData);
    } catch (error) {
      console.error('Failed to load sessions:', error);
    } finally {
      setLoading(false);
    }
  };

  const formatDuration = (seconds: number | null) => {
    if (seconds === null) return 'Active';
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const secs = seconds % 60;
    if (hours > 0) {
      return `${hours}h ${minutes}m ${secs}s`;
    } else if (minutes > 0) {
      return `${minutes}m ${secs}s`;
    }
    return `${secs}s`;
  };

  const formatTime = (isoString: string) => {
    const date = new Date(isoString);
    return date.toLocaleTimeString();
  };

  const handleAssignSession = async (
    sessionId: number,
    projectId: number | null,
    customerId: number | null
  ) => {
    try {
      await invoke('assign_session', {
        sessionId,
        projectId,
        customerId,
      });
      loadData();
    } catch (error) {
      console.error('Failed to assign session:', error);
      alert(`Failed to assign session: ${error}`);
    }
  };

  if (loading) {
    return (
      <div className="flex items-center justify-center py-8">
        <div className="text-gray-500">Loading sessions...</div>
      </div>
    );
  }

  if (sessions.length === 0) {
    return (
      <div className="text-center py-8 text-gray-500">
        No sessions recorded for today. Start tracking to see sessions here.
      </div>
    );
  }

  return (
    <div className="space-y-2">
      {sessions.map((session) => (
        <div
          key={session.id}
          className="bg-white border border-gray-200 rounded-lg p-4 hover:shadow-md transition"
        >
          <div className="flex items-start justify-between gap-4">
            <div className="flex-1 min-w-0">
              <div className="flex items-center gap-2 mb-1">
                <h3 className="font-semibold text-gray-900">{session.app_name}</h3>
                <span className="px-2 py-1 bg-gray-100 text-xs text-gray-600 rounded">
                  {formatDuration(session.duration_seconds)}
                </span>
              </div>
              {session.window_title && (
                <p className="text-sm text-gray-600 truncate mb-2">{session.window_title}</p>
              )}
              <div className="flex items-center gap-4 text-xs text-gray-500">
                <span>Start: {formatTime(session.start_time)}</span>
                {session.end_time && <span>End: {formatTime(session.end_time)}</span>}
              </div>
              <div className="flex items-center gap-2 mt-2">
                <select
                  className="text-xs border border-gray-300 rounded px-2 py-1"
                  value={session.project_id || ''}
                  onChange={(e) =>
                    handleAssignSession(
                      session.id,
                      e.target.value ? parseInt(e.target.value) : null,
                      session.customer_id
                    )
                  }
                >
                  <option value="">No Project</option>
                  {projects.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.name}
                    </option>
                  ))}
                </select>
                <select
                  className="text-xs border border-gray-300 rounded px-2 py-1"
                  value={session.customer_id || ''}
                  onChange={(e) =>
                    handleAssignSession(
                      session.id,
                      session.project_id,
                      e.target.value ? parseInt(e.target.value) : null
                    )
                  }
                >
                  <option value="">No Customer</option>
                  {customers.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.name}
                    </option>
                  ))}
                </select>
              </div>
            </div>
            <button
              onClick={() => onExcludeApp(session.app_name)}
              className="px-3 py-1 text-xs bg-red-50 text-red-600 rounded hover:bg-red-100 transition"
            >
              Exclude App
            </button>
          </div>
        </div>
      ))}
    </div>
  );
}
