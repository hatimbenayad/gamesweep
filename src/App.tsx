function App() {
  return (
    <div className="min-h-screen bg-[#09090b] text-[#fafafa] flex flex-col">
      <header className="border-b border-zinc-800 px-6 py-4">
        <h1 className="text-xl font-semibold tracking-tight">GameSweep</h1>
        <p className="text-sm text-zinc-400 mt-1">
          Reclaim disk space from forgotten game installs.
        </p>
      </header>
      <main className="flex-1 flex items-center justify-center">
        <p className="text-zinc-500 text-sm">Ready to scan.</p>
      </main>
    </div>
  );
}

export default App;
