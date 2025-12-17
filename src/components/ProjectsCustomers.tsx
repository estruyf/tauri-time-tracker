import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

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

interface ProjectsCustomersProps {
  refreshTrigger: number;
  onDataChange: () => void;
}

export function ProjectsCustomers({ refreshTrigger, onDataChange }: ProjectsCustomersProps) {
  const [projects, setProjects] = useState<Project[]>([]);
  const [customers, setCustomers] = useState<Customer[]>([]);
  const [newProjectName, setNewProjectName] = useState('');
  const [newCustomerName, setNewCustomerName] = useState('');
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadData();
  }, [refreshTrigger]);

  const loadData = async () => {
    try {
      const [projectsData, customersData] = await Promise.all([
        invoke<Project[]>('list_projects'),
        invoke<Customer[]>('list_customers'),
      ]);
      setProjects(projectsData);
      setCustomers(customersData);
    } catch (error) {
      console.error('Failed to load data:', error);
    }
  };

  const handleCreateProject = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newProjectName.trim()) return;

    setLoading(true);
    try {
      await invoke('create_project', { name: newProjectName.trim() });
      setNewProjectName('');
      await loadData();
      onDataChange();
    } catch (error) {
      console.error('Failed to create project:', error);
      alert(`Failed to create project: ${error}`);
    } finally {
      setLoading(false);
    }
  };

  const handleCreateCustomer = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newCustomerName.trim()) return;

    setLoading(true);
    try {
      await invoke('create_customer', { name: newCustomerName.trim() });
      setNewCustomerName('');
      await loadData();
      onDataChange();
    } catch (error) {
      console.error('Failed to create customer:', error);
      alert(`Failed to create customer: ${error}`);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
      <div className="bg-white rounded-lg shadow p-6">
        <h2 className="text-xl font-bold mb-4">Projects</h2>
        <form onSubmit={handleCreateProject} className="mb-4">
          <div className="flex gap-2">
            <input
              type="text"
              value={newProjectName}
              onChange={(e) => setNewProjectName(e.target.value)}
              placeholder="New project name"
              className="flex-1 px-3 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500"
            />
            <button
              type="submit"
              disabled={loading || !newProjectName.trim()}
              className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed transition"
            >
              Add
            </button>
          </div>
        </form>
        <div className="space-y-2">
          {projects.length === 0 ? (
            <div className="text-gray-500 text-sm">No projects yet</div>
          ) : (
            projects.map((project) => (
              <div
                key={project.id}
                className="px-3 py-2 bg-gray-50 rounded border border-gray-200"
              >
                <div className="font-medium text-gray-900">{project.name}</div>
              </div>
            ))
          )}
        </div>
      </div>

      <div className="bg-white rounded-lg shadow p-6">
        <h2 className="text-xl font-bold mb-4">Customers</h2>
        <form onSubmit={handleCreateCustomer} className="mb-4">
          <div className="flex gap-2">
            <input
              type="text"
              value={newCustomerName}
              onChange={(e) => setNewCustomerName(e.target.value)}
              placeholder="New customer name"
              className="flex-1 px-3 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500"
            />
            <button
              type="submit"
              disabled={loading || !newCustomerName.trim()}
              className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed transition"
            >
              Add
            </button>
          </div>
        </form>
        <div className="space-y-2">
          {customers.length === 0 ? (
            <div className="text-gray-500 text-sm">No customers yet</div>
          ) : (
            customers.map((customer) => (
              <div
                key={customer.id}
                className="px-3 py-2 bg-gray-50 rounded border border-gray-200"
              >
                <div className="font-medium text-gray-900">{customer.name}</div>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
