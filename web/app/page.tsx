"use client";

import dynamic from "next/dynamic";

const SparqlEditor = dynamic(() => import("./yasgui"), { ssr: false });

export function FetchGeoZarrDocs() {
	return (
		<section className="mx-auto max-w-full space-y-6 rounded border border-slate-200 bg-white p-6 text-slate-800 shadow-sm dark:border-slate-800 dark:bg-slate-950 dark:text-slate-100">
			<header className="space-y-1.5 border-b border-slate-200 pb-4 dark:border-slate-800">
				<div className="flex items-center gap-2">
					<h2 className="font-mono text-lg font-semibold">fetchGeoZarr</h2>
				</div>
				<p className="text-sm text-slate-600 dark:text-slate-400">
					Fetches data from a GeoZarr dataset for a spatial cell, dimension
					selection, and variable inside a SPARQL query.
				</p>
			</header>

			<div className="space-y-2">
				<h3 className="text-xs font-semibold tracking-wider text-slate-500 uppercase dark:text-slate-400">
					Example Calls
				</h3>
				<p className="text-sm text-slate-600 dark:text-slate-400">
					The data variable that is queried in the examples is part of the{" "}
					<a
						href="https://data.hub.geosphere.at/en/dataset/spartacus-v3-1q-1km"
						className="font-medium text-zinc-950 dark:text-zinc-50"
					>
						SPARTACUS-v3 (1 q): Seasonal climate data for Austria
					</a>{" "}
					dataset. Specifically, RR represents the precipitation sum in kg/m^2
					derived from daily sums measured between 07:00 CET of the respective
					day and 07:00 CET of the following day.
				</p>
				<pre className="overflow-x-auto rounded bg-slate-900 p-4 font-mono text-xs leading-relaxed text-slate-100">
					<code>{`<https://geosphere.at/fetchGeoZarr>('https://webgis.geoinformation.dev/geozarr/spartacus_mat.icechunk.zarr', 'RR', ?cell, '{"time":{"Range":{"start":"2025-09-01","end":"2025-12-01"}}}')`}</code>
				</pre>
				<pre className="overflow-x-auto rounded bg-slate-900 p-4 font-mono text-xs leading-relaxed text-slate-100">
					<code>{`<https://geosphere.at/fetchGeoZarr>('https://webgis.geoinformation.dev/geozarr/spartacus_mat.icechunk.zarr', 'RR', ?cell, '{"time":{"Point":"2025-09-01"}}')`}</code>
				</pre>
			</div>

			<div className="space-y-2">
				<h3 className="text-xs font-semibold tracking-wider text-slate-500 uppercase dark:text-slate-400">
					Arguments
				</h3>
				<pre className="overflow-x-auto rounded bg-slate-900 p-4 font-mono text-xs leading-relaxed text-slate-100">
					<code>{`<https://geosphere.at/fetchGeoZarr>(?url, ?dataVariable, ?cell, ?queryCoords)`}</code>
				</pre>
				<div className="overflow-x-auto rounded border border-slate-200 dark:border-slate-800">
					<table className="w-full text-left text-sm">
						<thead className="bg-slate-50 text-xs font-medium text-slate-600 dark:bg-slate-900 dark:text-slate-300">
							<tr>
								<th className="px-4 py-2.5">Argument</th>
								<th className="px-4 py-2.5">Type</th>
								<th className="px-4 py-2.5">Description</th>
							</tr>
						</thead>
						<tbody className="divide-y divide-slate-200 dark:divide-slate-800">
							<tr>
								<td className="px-4 py-2.5 font-mono text-xs font-medium">
									?url
								</td>
								<td className="px-4 py-2.5 font-mono text-xs text-slate-500 dark:text-slate-400">
									string
								</td>
								<td className="px-4 py-2.5 text-slate-700 dark:text-slate-300">
									URL of the remote Zarr or Icechunk store
								</td>
							</tr>
							<tr>
								<td className="px-4 py-2.5 font-mono text-xs font-medium">
									?dataVariable
								</td>
								<td className="px-4 py-2.5 font-mono text-xs text-slate-500 dark:text-slate-400">
									string
								</td>
								<td className="px-4 py-2.5 text-slate-700 dark:text-slate-300">
									name of the dataset variable
								</td>
							</tr>
							<tr>
								<td className="px-4 py-2.5 font-mono text-xs font-medium">
									?cell
								</td>
								<td className="px-4 py-2.5 font-mono text-xs text-slate-500 dark:text-slate-400">
									named node | variable
								</td>
								<td className="px-4 py-2.5 text-slate-700 dark:text-slate-300">
									spatial cell identifier given as a named node or variable
								</td>
							</tr>
							<tr>
								<td className="px-4 py-2.5 font-mono text-xs font-medium">
									?queryCoords
								</td>
								<td className="px-4 py-2.5 font-mono text-xs text-slate-500 dark:text-slate-400">
									string
								</td>
								<td className="px-4 py-2.5 text-slate-700 dark:text-slate-300">
									JSON string defining dimensional slices (either point or
									interval)
								</td>
							</tr>
						</tbody>
					</table>
				</div>
			</div>

			<div className="rounded bg-slate-50 p-4 text-xs leading-relaxed text-slate-600 dark:bg-slate-900 dark:text-slate-400">
				<p className="font-medium text-slate-800 dark:text-slate-200">
					Formatting notes
				</p>
				<ul className="mt-1.5 list-disc space-y-1 pl-4">
					<li>
						Wrap string arguments in single quotes (
						<code className="font-mono">&apos;...&apos;</code>) and use double
						quotes (<code className="font-mono">&quot;...&quot;</code>) inside
						it.
					</li>
					<li>
						Use ISO date or timestamp strings (such as{" "}
						<code className="font-mono">&quot;2025-09-01&quot;</code> or{" "}
						<code className="font-mono">&quot;2025-09-01T00:00:00Z&quot;</code>)
						for time bounds.
					</li>
					<li>
						Range queries accept null values, which are interpreted as open
						ended intervals.
					</li>
				</ul>
			</div>
		</section>
	);
}

export default function Home() {
	return (
		<div className="flex flex-col flex-1 items-center justify-center bg-zinc-50 font-sans dark:bg-black">
			<main className="flex flex-1 w-full max-w-5xl flex-col items-center justify-between gap-4 py-24 px-16 bg-white dark:bg-black sm:items-start">
				<div className="flex flex-col items-center gap-4 text-center sm:items-start sm:text-left">
					<h1 className="max-w-l text-3xl font-semibold leading-10 tracking-tight text-black dark:text-zinc-50">
						RDF Fusion and GeoZarr query engine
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
						query engine. In addition to regular RDF data storage supported by
						RDF Fusion, which can be either{" "}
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
						stores. Both regular Zarr and{" "}
						<a
							href="https://icechunk.io"
							className="font-medium text-zinc-950 dark:text-zinc-50"
						>
							Icechunk
						</a>{" "}
						storage backends are supported. The GeoZarr store is sampled in
						space at the centroids of the{" "}
						<a
							href="https://a5geo.org"
							className="font-medium text-zinc-950 dark:text-zinc-50"
						>
							A5
						</a>{" "}
						cells. The results of GeoZarr queries are presented as{" "}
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
				<FetchGeoZarrDocs></FetchGeoZarrDocs>
				<SparqlEditor></SparqlEditor>
			</main>
		</div>
	);
}
