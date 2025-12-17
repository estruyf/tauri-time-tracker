import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface HeaderProps {
  onRefresh: () => void;
}

export function Header({ onRefresh }: HeaderProps) {
  const [isTracking, setIsTracking] = useState(false);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    checkTrackingStatus();
  }, []);

  const checkTrackingStatus = async () => {
    try {
      const status = await invoke<boolean>('is_tracking');
      setIsTracking(status);
    } catch (error) {
      console.error('Failed to check tracking status:', error);
    }
  };

  const handleStartTracking = async () => {
    setLoading(true);
    try {
      await invoke('start_tracking', { pollSeconds: 2 });
      setIsTracking(true);
      onRefresh();
    } catch (error) {
      console.error('Failed to start tracking:', error);
      alert(`Failed to start tracking: ${error}`);
    } finally {
      setLoading(false);
    }
  };

  const handleStopTracking = async () => {
    setLoading(true);
    try {
      await invoke('stop_tracking');
      setIsTracking(false);
      onRefresh();
    } catch (error) {
      console.error('Failed to stop tracking:', error);
      alert(`Failed to stop tracking: ${error}`);
    } finally {
      setLoading(false);
    }
  };

  return (
    <header className="bg-white shadow-sm border-b border-gray-200">
      <div className="max-w-7xl mx-auto px-4 py-4 sm:px-6 lg:px-8">
        <div className="flex items-center justify-between">
          <h1 className="text-2xl font-bold text-gray-900">Time Tracker</h1>
          <div className="flex items-center gap-3">
            <div className="flex items-center gap-2">
              <div className={`h-3 w-3 rounded-full ${isTracking ? 'bg-green-500' : 'bg-gray-400'}`}></div>
              <span className="text-sm text-gray-600">
                {isTracking ? 'Tracking' : 'Stopped'}
              </span>
            </div>
            {!isTracking ? (
              <button
                onClick={handleStartTracking}
                disabled={loading}
                className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed transition"
              >
                {loading ? 'Starting...' : 'Start Tracking'}
              </button>
            ) : (
              <button
                onClick={handleStopTracking}
                disabled={loading}
                className="px-4 py-2 bg-red-600 text-white rounded-lg hover:bg-red-700 disabled:opacity-50 disabled:cursor-not-allowed transition"
              >
                {loading ? 'Stopping...' : 'Stop Tracking'}
              </button>
            )}
            <button
              onClick={onRefresh}
              className="px-4 py-2 bg-gray-100 text-gray-700 rounded-lg hover:bg-gray-200 transition"
            >
              Refresh
            </button>
          </div>
        </div>
      </div>
    </header>
  );
}
