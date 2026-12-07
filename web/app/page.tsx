"use client";

import dynamic from "next/dynamic";

const SparqlEditor = dynamic(() => import("./yasgui"), { ssr: false });

const sparqlQuery = `
<https://geosphere.at/fetchGeoZarr>(?cell, '{"time": {"Point":  "2025-09-01"}}', 'RR')
`;

const sparqlRangeQuery = `
<https://geosphere.at/fetchGeoZarr>(?cell, '{"time":{"Range":{"start":"2025-09-01","end":"2025-12-01"}}}', 'RR')
`;

export function SparqlQueryBlock({ query = sparqlQuery }: { query?: string }) {
	return (
		<pre className="max-w-full overflow-x-auto rounded-lg bg-slate-900 p-4 text-sm leading-relaxed text-slate-100">
			<code className="font-mono whitespace-pre">{query}</code>
		</pre>
	);
}

export default function Home() {
	return (
		<div className="flex flex-col flex-1 items-center justify-center bg-zinc-50 font-sans dark:bg-black">
			<main className="flex flex-1 w-full max-w-4xl flex-col items-center justify-between gap-6 py-32 px-16 bg-white dark:bg-black sm:items-start">
				<div className="flex flex-col items-center gap-6 text-center sm:items-start sm:text-left">
					<h1 className="max-w-l text-3xl font-semibold leading-10 tracking-tight text-black dark:text-zinc-50">
						RDF Fusion query engine
					</h1>
					<p className="max-w-l text-lg leading-8 text-zinc-600 dark:text-zinc-400">
						This proof of concept demonstrates the integation of external data
						sources into SPARQL queries based on the{" "}
						<a
							href="https://codeberg.org/tschwarzinger/rdf-fusion"
							className="font-medium text-zinc-950 dark:text-zinc-50"
						>
							RDF Fusion
						</a>{" "}
						query engine. In addition to regular RDF data sources, which can be
						either{" "}
						<a
							href="https://parquet.apache.org/"
							className="font-medium text-zinc-950 dark:text-zinc-50"
						>
							Parquet
						</a>{" "}
						or{" "}
						<a
							href="https://delta.io"
							className="font-medium text-zinc-950 dark:text-zinc-50"
						>
							Deltalake
						</a>{" "}
						tables, this proof of concept extends the query engine with a User
						Defined Function (UDF) that allows querying external{" "}
						<a
							href="https://geozarr.org/"
							className="font-medium text-zinc-950 dark:text-zinc-50"
						>
							GeoZarr
						</a>{" "}
						data sources. The results of GeoZarr queries are presented as{" "}
						<a
							href="https://neverblink-oss.github.io/rdf-tensor/"
							className="font-medium text-zinc-950 dark:text-zinc-50"
						>
							RDF Tensor
						</a>{" "}
						literals, which are extended with additional metadata about
						retrieved coordinate values.
					</p>
				</div>
				<SparqlQueryBlock></SparqlQueryBlock>
				<SparqlQueryBlock query={sparqlRangeQuery}></SparqlQueryBlock>
				<SparqlEditor></SparqlEditor>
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
