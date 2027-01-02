import { useState, useEffect } from 'react';
import { Navigate, Routes, Route } from 'react-router';
import { ThemeProvider } from './components/ThemeProvider';
import Login from "./pages/Login"
import NotFound from "./pages/NotFound"
import TypeTraining from './pages/TypeTraining';
import Mistakes from './pages/Mistakes';
import { getLanguage, type Language } from './i18n/translations';

export default function App() {
  const [lang, setLang] = useState<Language>(getLanguage());

  useEffect(() => {
    const handleLangChange = (e: Event) => {
      setLang((e as CustomEvent<Language>).detail);
    };
    window.addEventListener('moyan:lang-change', handleLangChange);
    return () => window.removeEventListener('moyan:lang-change', handleLangChange);
  }, []);

  return (
    <ThemeProvider>
      <div key={lang}>
        <Routes>
          <Route path="/" element={<Navigate to="/type" replace />} />
          <Route path="/login" element={<Login />} />
          <Route path="/type" element={<TypeTraining />} />
          <Route path="/mistakes" element={<Mistakes />} />
          <Route path="*" element={<NotFound />} />
        </Routes>
      </div>
    </ThemeProvider>
  );
}
