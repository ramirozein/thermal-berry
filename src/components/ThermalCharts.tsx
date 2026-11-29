import {LineChart} from "./LineChart";
import {Card} from "./ui";
import type {HistoryPoint} from "../lib/chart";
import type {TempUnit} from "../lib/ipc";
import {formatTemp} from "../lib/utils";

export function ThermalCharts({
    temperatureSeries, fanSeries, endMs, spanSecs, unit, temperatureUnavailable, fanUnavailable,
}: {
    temperatureSeries: HistoryPoint[];
    fanSeries: HistoryPoint[];
    endMs: number;
    spanSecs: number;
    unit: TempUnit;
    temperatureUnavailable?: boolean;
    fanUnavailable?: boolean;
}) {
    return (
        <div className="grid gap-4 lg:grid-cols-2">
            <Card className="p-5">
                <div className="mb-5 flex items-start justify-between">
                    <div>
                        <h2 className="text-sm font-semibold">Temperature</h2>
                        <p className="mt-1 text-xs text-muted-foreground">
                            Max across sensors · last {Math.round(spanSecs / 60)} min
                        </p>
                    </div>
                </div>
                <LineChart
                    label="Temperature history"
                    series={temperatureSeries}
                    unavailable={temperatureUnavailable}
                    endMs={endMs}
                    min={30}
                    max={90}
                    spanSecs={spanSecs}
                    formatValue={(v) => formatTemp(v, unit)}
                />
            </Card>
            <Card className="p-5">
                <div className="mb-5 flex items-start justify-between">
                    <div>
                        <h2 className="text-sm font-semibold">Fans</h2>
                        <p className="mt-1 text-xs text-muted-foreground">Combined average</p>
                    </div>
                </div>
                <LineChart
                    label="Fan speed history"
                    series={fanSeries}
                    unavailable={fanUnavailable}
                    endMs={endMs}
                    min={0}
                    max={6000}
                    spanSecs={spanSecs}
                    formatValue={(v) => `${Math.round(v).toLocaleString()} RPM`}
                />
            </Card>
        </div>
    );
}
