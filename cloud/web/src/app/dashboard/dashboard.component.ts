import {Component} from '@angular/core';
import {MatCard, MatCardContent, MatCardHeader, MatCardTitle} from "@angular/material/card";
import {TripService} from "../service/trip.service";
import {Trip} from "../model/trip";
import {NgForOf} from "@angular/common";
import {LeafletModule} from '@asymmetrik/ngx-leaflet';
import {circle, latLng, polygon, tileLayer} from "leaflet";
import {LeafletMapComponent} from "../leaflet-map/leaflet-map.component";
import {MatSidenavContainer, MatSidenavModule} from "@angular/material/sidenav";
import {MatCheckbox} from "@angular/material/checkbox";

@Component({
  selector: 'app-dashboard',
  standalone: true,
  imports: [
    MatCard,
    MatCardHeader,
    MatCardContent,
    MatCardTitle,
    NgForOf,
    LeafletModule,
    LeafletMapComponent,
    MatSidenavContainer,
    MatSidenavModule,
    MatCheckbox,
  ],
  templateUrl: './dashboard.component.html',
  styleUrl: './dashboard.component.css'
})
export class DashboardComponent {
  public trips: Trip[] = [];
  public chosenTrip: Trip | undefined;

  constructor(private tripService: TripService) {
    tripService.loadTrips().subscribe(
      trips => this.trips = trips,
      error => console.error('Error fetching trips:', error)
    )
  }

  handleTripClick(trip: Trip) {
    this.chosenTrip = trip;
  }
}
