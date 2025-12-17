import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Header } from "./components/Header";
import { SessionsList } from "./components/SessionsList";
import { DailySummary } from "./components/DailySummary";
import { ProjectsCustomers } from "./components/ProjectsCustomers";

function App() {
  const [refreshTrigger, setRefreshTrigger] = useState(0);
  const today = new Date().toISOString().split('T')[0];

  const handleRefresh = () => {
    setRefreshTrigger(prev => prev + 1);
  };

  const handleExcludeApp = async (appName: string) => {
    try {
      await invoke('add_excluded_app', { appName });
      alert(`App "${appName}" has been excluded from tracking`);
      handleRefresh();
    } catch (error) {
      console.error('Failed to exclude app:', error);
      alert(`Failed to exclude app: ${error}`);
    }
  };

  return (
    <div className="min-h-screen bg-gray-50">
      <Header onRefresh={handleRefresh} />
      
      <main className="max-w-7xl mx-auto px-4 py-6 sm:px-6 lg:px-8">
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-6 mb-6">
          <div className="lg:col-span-2">
            <div className="bg-white rounded-lg shadow p-6">
              <h2 className="text-xl font-bold mb-4">Today's Sessions</h2>
              <SessionsList
                date={today}
                refreshTrigger={refreshTrigger}
                onExcludeApp={handleExcludeApp}
              />
            </div>
          </div>
          
          <div>
            <DailySummary date={today} refreshTrigger={refreshTrigger} />
          </div>
        </div>

        <ProjectsCustomers
          refreshTrigger={refreshTrigger}
          onDataChange={handleRefresh}
        />
      </main>
    </div>
  );
}

export default App;
