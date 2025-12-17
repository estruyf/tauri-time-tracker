import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface DailySummary {
  app_name: string;
  total_duration_seconds: number;
}

interface DailySummaryProps {
  date: string;
  refreshTrigger: number;
}

export function DailySummary({ date, refreshTrigger }: DailySummaryProps) {
  const [summary, setSummary] = useState<DailySummary[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    loadSummary();
  }, [date, refreshTrigger]);

  const loadSummary = async () => {
    setLoading(true);
    try {
      const data = await invoke<DailySummary[]>('daily_summary_for_date', { date });
      setSummary(data);
    } catch (error) {
      console.error('Failed to load summary:', error);
    } finally {
      setLoading(false);
    }
  };

  const formatDuration = (seconds: number) => {
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    if (hours > 0) {
      return `${hours}h ${minutes}m`;
    }
    return `${minutes}m`;
  };

  const totalSeconds = summary.reduce((acc, item) => acc + item.total_duration_seconds, 0);

  if (loading) {
    return (
      <div className="bg-white rounded-lg shadow p-6">
        <h2 className="text-xl font-bold mb-4">Daily Summary</h2>
        <div className="text-gray-500">Loading summary...</div>
      </div>
    );
  }

  return (
    <div className="bg-white rounded-lg shadow p-6">
      <h2 className="text-xl font-bold mb-4">Daily Summary</h2>
      {summary.length === 0 ? (
        <div className="text-gray-500">No data available</div>
      ) : (
        <>
          <div className="mb-4 pb-4 border-b border-gray-200">
            <div className="text-sm text-gray-600">Total Time</div>
            <div className="text-2xl font-bold text-gray-900">{formatDuration(totalSeconds)}</div>
          </div>
          <div className="space-y-3">
            {summary.map((item) => (
              <div key={item.app_name} className="flex items-center justify-between">
                <div className="flex-1">
                  <div className="font-medium text-gray-900">{item.app_name}</div>
                  <div className="text-sm text-gray-500">
                    {((item.total_duration_seconds / totalSeconds) * 100).toFixed(1)}% of total
                  </div>
                </div>
                <div className="text-right">
                  <div className="font-semibold text-gray-900">
                    {formatDuration(item.total_duration_seconds)}
                  </div>
                </div>
              </div>
            ))}
          </div>
        </>
      )}
    </div>
  );
}
