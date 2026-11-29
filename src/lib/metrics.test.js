import {expect, test} from "bun:test";
import {thermalPoint} from "./metrics";
import {buildHistoryPath} from "./chart";
import {formatTemp} from "./utils";

const available = (value) => ({status: "available", timestampMs: 1000, value});
const snapshot = {
    temperatures: available([{celsius: 55}]),
    temperatureExpiresMs: 2000,
    gpuFanSpeeds: [{rpm: 0}],
    thermalZones: available([{celsius: 70}]),
    fanSpeeds: available([{rpm: 1800}]),
    hardwareExpiresMs: 3000,
};

test("thermal aggregation includes zero RPM and expires each sensor source independently", () => {
    expect(thermalPoint(snapshot, 2000)).toEqual({timestampMs: 2000, temperature: 70, rpm: 900});
    expect(thermalPoint(snapshot, 2500)).toEqual({timestampMs: 2500, temperature: 70, rpm: 1800});
    expect(thermalPoint(snapshot, 3500)).toEqual({timestampMs: 3500, temperature: null, rpm: null});
    expect(formatTemp(70, "fahrenheit")).toBe("158°F");
});

test("an unavailable sample breaks the shared chart path", () => {
    const series = [
        {timestampMs: 1000, value: 0},
        {timestampMs: 2000, value: null},
        {timestampMs: 3000, value: 1800},
    ];
    const {path, lastValue} = buildHistoryPath(series, 3000, 3, 0, 6000);
    expect(path.match(/M/g)).toHaveLength(2);
    expect(lastValue).toBe(1800);
});
