export default function Welcome() {
    return (
        <main className="flex flex-1 items-center justify-center px-6 py-16">
            <div className="flex max-w-xl flex-col gap-6 text-center">
                <h1 className="font-serif text-6xl tracking-tight">Pitwall</h1>

                <p className="text-lg leading-8 text-[#706f6c] dark:text-[#A1A09A]">
                    A self-hostable, open source prediction league for motorsport. Start a private league with your
                    friends, predict the top three before each race weekend, and score points by the rules your league
                    sets.
                </p>
            </div>
        </main>
    );
}
