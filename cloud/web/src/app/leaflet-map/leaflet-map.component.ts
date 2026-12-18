import {Component, Input, OnChanges, OnInit, SimpleChanges} from '@angular/core';
import * as L from 'leaflet';
import {CircleMarker} from 'leaflet';
import {SonarDataService} from "../service/sonar-data.service";
import {SonarData, Trip} from "../model/trip";
import {TripService} from "../service/trip.service";

@Component({
  selector: 'app-leaflet-map',
  standalone: true,
  imports: [],
  templateUrl: './leaflet-map.component.html',
  styleUrl: './leaflet-map.component.css'
})
export class LeafletMapComponent implements OnInit, OnChanges {
  @Input() chosenTrip: Trip | undefined;
  map!: L.Map;

  constructor(private sonarDataService: SonarDataService, private tripService: TripService) {

  }

  ngOnChanges(changes: SimpleChanges): void {
    if (this.chosenTrip) {
      const startSonarData = this.chosenTrip.startSonarData;
      this.map.setView({
        lat: startSonarData.latitude,
        lng: startSonarData.longitude
      })
      this.removeAllMarkers();
      this.sonarDataService.loadTripsBySession(this.chosenTrip.sessionId)
        .subscribe(arr => {
          arr.map(el => {
            let circleMarker = this.buildCircleMarker(el);
            circleMarker.addTo(this.map)
          })
        })
    }
  }

  private removeAllMarkers() {
    this.map.eachLayer(layer => {
      if (layer instanceof L.CircleMarker) {
        layer.remove()
      }
    })
  }

  ngOnInit(): void {
    this.map = L.map('map');
    const map = this.map
    map.setView([51.505, -0.09], 13);

    L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
      attribution: '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors'
    }).addTo(map);
    navigator
      .geolocation
      .getCurrentPosition((position) => {
        const lat = position.coords.latitude;
        const lng = position.coords.longitude;
        map.setView([lat, lng], 13);
        const currLocation = new CircleMarker({lat, lng}, {radius: 2})
        currLocation.addTo(map);
      })

    map.on('zoom', () => {
        if (map.getZoom() > 12) {
          this.loadPoints(map)
        }
      }
    )
    map.on('moveend', () => {
      if (map.getZoom() > 12) {
        this.loadPoints(map)
      }
    })
  }

  private loadPoints(map: L.Map) {
    const bounds = map.getBounds();
    this.sonarDataService.loadTrips({
      'north': bounds.getNorth(),
      'east': bounds.getEast(),
      'south': bounds.getSouth(),
      'west': bounds.getWest()
    }).subscribe(arr => {
      for (const sonarData of arr) {
        const point = this.buildCircleMarker(sonarData);
        point.addTo(map)
      }
    })
  }

  private buildCircleMarker(sonarData: SonarData) {
    return new CircleMarker({lat: sonarData.latitude, lng: sonarData.longitude},
      {radius: 5, color: getColor(sonarData.depth)});
  }
}

function getColor(number: number): string {
  let depthGradientElement = depthGradient[number];
  const red = depthGradientElement[0]
  const green = depthGradientElement[1]
  const blue = depthGradientElement[2]

  // Format the RGB values into a CSS color string
  return `rgb(${red}, ${green}, ${blue})`;
}

const depthGradient: number[][] = [
  [172, 238, 246],
  [192, 225, 233],
  [179, 217, 228],
  [166, 209, 223],
  [154, 201, 218],
  [141, 193, 214],
  [129, 185, 210],
  [117, 177, 206],
  [104, 169, 202],
  [92, 161, 198],
  [80, 153, 194],
  [68, 145, 190],
  [56, 137, 186],
  [43, 128, 182],
  [28, 120, 178],
  [7, 112, 173],
  [0, 104, 169],
  [0, 95, 164],
  [0, 87, 159],
  [0, 79, 154],
  [0, 70, 148],
  [0, 62, 142],
  [0, 54, 136],
  [0, 45, 129],
  [0, 36, 122],
  [0, 27, 115],
  [0, 16, 107],
  [0, 4, 99],
];


