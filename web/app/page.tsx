export default function Home() {
	return (
		<div className="flex flex-col flex-1 items-center justify-center bg-zinc-50 font-sans dark:bg-black">
			<main className="flex flex-1 w-full max-w-3xl flex-col items-center justify-between py-32 px-16 bg-white dark:bg-black sm:items-start">
				<div className="flex flex-col items-center gap-6 text-center sm:items-start sm:text-left">
					<h1 className="max-w-l text-3xl font-semibold leading-10 tracking-tight text-black dark:text-zinc-50">
						RDF-Fusion query engine
					</h1>
					<p className="max-w-l text-lg leading-8 text-zinc-600 dark:text-zinc-400">
						A proof of concept targeting the integation of different data
						sources with SPARQL queries based on the{" "}
						<a
							href="https://codeberg.org/tschwarzinger/rdf-fusion"
							className="font-medium text-zinc-950 dark:text-zinc-50"
						>
							RDF-Fusion
						</a>{" "}
						query engine. In addition to regular RDF sources, which can be
						stored and queried as quad-tables in either Parquet or Deltalake
						format, this proof of concept extends the query engine with a user
						defined function (UDF) that allows querying external GeoZarr data
						sources. The results of Zarr queries are currently presented in a
						modified version of{" "}
						<a
							href="https://neverblink-oss.github.io/rdf-tensor/"
							className="font-medium text-zinc-950 dark:text-zinc-50"
						>
							RDF tensor
						</a>
						, enriched with additional metadata about retrieved coordinate
						values.
					</p>
				</div>
				<div className="flex flex-col gap-4 text-base font-medium sm:flex-row">
					<a
						className="flex h-12 w-full items-center justify-center rounded-full border border-solid border-black/8 px-5 transition-colors hover:border-transparent hover:bg-black/4 dark:border-white/[.145] dark:hover:bg-[#1a1a1a] md:w-39.5"
						href="/"
						target="_blank"
						rel="noopener noreferrer"
					>
						Documentation
					</a>
				</div>
			</main>
		</div>
	);
}
