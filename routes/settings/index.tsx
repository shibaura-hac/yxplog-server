import { Navbar } from "../../components/Navbar.tsx";
import SettingsForm from "../../islands/SettingsForm.tsx";

export default function SettingsPage() {
  return (
    <>
      <Navbar operator="" onOperatorChange={() => {}} isError={false} isContestMode={false} onContestModeChange={() => {}} />
      <div className="pt-16 md:pt-24 pb-8 px-4 md:px-8 max-w-4xl mx-auto">
        <h1 className="text-2xl md:text-3xl font-bold mb-4 md:mb-8">Settings</h1>
        <SettingsForm />
      </div>
    </>
  );
}
