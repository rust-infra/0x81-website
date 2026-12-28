import { AdminAuthProvider } from "@/auth/AdminAuthContext";
import AdminLayout from "@/layouts/AdminLayout";
import ConfigsPage from "@/pages/ConfigsPage";
import CollectJobDetailPage from "@/pages/collect/CollectJobDetailPage";
import CollectJobsPage from "@/pages/collect/CollectJobsPage";
import DeckCardsPage from "@/pages/DeckCardsPage";
import DecksPage from "@/pages/DecksPage";
import ImportExportPage from "@/pages/ImportExportPage";
import LoginPage from "@/pages/LoginPage";
import SettingsPage from "@/pages/SettingsPage";
import TodayPage from "@/pages/TodayPage";
import UserDetailPage from "@/pages/UserDetailPage";
import UsersPage from "@/pages/UsersPage";
import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";

export default function App() {
  return (
    <AdminAuthProvider>
      <BrowserRouter>
        <Routes>
          <Route path="/login" element={<LoginPage />} />
          <Route element={<AdminLayout />}>
            <Route path="/" element={<Navigate to="/today" replace />} />
            <Route path="/today" element={<TodayPage />} />
            <Route path="/decks" element={<DecksPage />} />
            <Route path="/decks/:deckId/cards" element={<DeckCardsPage />} />
            <Route path="/import" element={<ImportExportPage />} />
            <Route path="/collect" element={<CollectJobsPage />} />
            <Route path="/collect/:jobId" element={<CollectJobDetailPage />} />
            <Route path="/configs" element={<ConfigsPage />} />
            <Route path="/settings" element={<SettingsPage />} />
            <Route path="/users" element={<UsersPage />} />
            <Route path="/users/:id" element={<UserDetailPage />} />
          </Route>
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </BrowserRouter>
    </AdminAuthProvider>
  );
}
